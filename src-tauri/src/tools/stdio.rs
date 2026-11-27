use crate::db::Result;
use serde_json::{json, Value};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};

pub const ID: &str = "stdio-reference";
pub const VERSION: &str = "2025-11-25";
const ARG: &str = "--continuum-mcp-stdio-reference";
const LIMIT: usize = 16 * 1024;

pub async fn request(method: &str, params: Value) -> Result<Value> {
    tokio::time::timeout(Duration::from_secs(5), exchange(method, params))
        .await
        .map_err(|_| "Bundled stdio fixture timed out.")?
}

async fn exchange(method: &str, params: Value) -> Result<Value> {
    use std::process::Stdio;
    let exe = std::env::current_exe()
        .and_then(|path| path.canonicalize())
        .map_err(|_| "Cannot locate the running application.")?;
    let metadata = exe
        .metadata()
        .map_err(|_| "Cannot verify the running executable.")?;
    if !metadata.is_file() || cfg!(test) {
        return Err("Bundled stdio requires the native Continuum executable.".into());
    }
    let directory =
        tempfile::tempdir().map_err(|_| "Cannot create the fixture working directory.")?;
    let mut child = tokio::process::Command::new(exe)
        .arg(ARG)
        .current_dir(directory.path())
        .env_clear()
        .kill_on_drop(true)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Cannot launch the bundled stdio fixture.")?;
    let mut input = child.stdin.take().ok_or("Stdio input unavailable.")?;
    let mut output =
        tokio::io::BufReader::new(child.stdout.take().ok_or("Stdio output unavailable.")?);
    let initialize = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":VERSION,"capabilities":{},"clientInfo":{"name":"Continuum","version":env!("CARGO_PKG_VERSION")}
    }});
    send(&mut input, &initialize).await?;
    let reply = response(&mut output, 1).await?;
    if reply["protocolVersion"] != VERSION || !reply["capabilities"]["tools"].is_object() {
        return Err("Unexpected bundled fixture protocol.".into());
    }
    send(
        &mut input,
        &json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    )
    .await?;
    send(
        &mut input,
        &json!({"jsonrpc":"2.0","id":2,"method":method,"params":params}),
    )
    .await?;
    let result = response(&mut output, 2).await?;
    drop(input);
    let exit = child
        .wait()
        .await
        .map_err(|_| "Cannot reap the bundled stdio process.")?;
    if !exit.success() {
        return Err("Bundled stdio process stopped with an error.".into());
    }
    Ok(result)
}

async fn send(input: &mut tokio::process::ChildStdin, message: &Value) -> Result<()> {
    let line = message.to_string() + "\n";
    if line.len() > LIMIT {
        return Err("Bundled stdio request exceeded its size limit.".into());
    }
    input
        .write_all(line.as_bytes())
        .await
        .map_err(|_| "Bundled stdio pipe closed.".into())
}

async fn response(
    output: &mut tokio::io::BufReader<tokio::process::ChildStdout>,
    id: i64,
) -> Result<Value> {
    use tokio::io::AsyncReadExt;
    let mut data = Vec::new();
    output
        .take(LIMIT as u64)
        .read_until(b'\n', &mut data)
        .await
        .map_err(|_| "Bundled stdio response interrupted.")?;
    if !data.ends_with(b"\n") {
        return Err("Bundled stdio response was missing or oversized.".into());
    }
    let message: Value =
        serde_json::from_slice(&data).map_err(|_| "Invalid bundled stdio response.")?;
    if message["id"] != id || message["jsonrpc"] != "2.0" || message.get("error").is_some() {
        return Err("Bundled stdio response rejected.".into());
    }
    message
        .get("result")
        .cloned()
        .ok_or("Missing bundled stdio result.".into())
}

#[derive(PartialEq, Eq)]
enum Phase {
    Start,
    AwaitConfirmation,
    Ready,
}

fn handle(value: &Value, phase: &mut Phase) -> Option<Value> {
    if value["jsonrpc"] != "2.0" {
        return None;
    }
    let result = match value["method"].as_str() {
        Some("initialize")
            if *phase == Phase::Start
                && value.get("id").is_some()
                && value["params"]["protocolVersion"] == VERSION =>
        {
            *phase = Phase::AwaitConfirmation;
            json!({"protocolVersion":VERSION,"capabilities":{"tools":{}},"serverInfo":{"name":"Continuum Stdio Reference","version":env!("CARGO_PKG_VERSION")}})
        }
        Some("notifications/initialized")
            if *phase == Phase::AwaitConfirmation && value.get("id").is_none() =>
        {
            *phase = Phase::Ready;
            return None;
        }
        Some("tools/list") if *phase == Phase::Ready => {
            json!({"tools":[{"name":"fixture_status","description":"Read the bundled stdio fixture status.",
            "inputSchema":{"type":"object","additionalProperties":false}}]})
        }
        Some("tools/call")
            if *phase == Phase::Ready
                && value["params"]["name"] == "fixture_status"
                && value["params"]["arguments"] == json!({}) =>
        {
            json!({"content":[],"structuredContent":{"fixture":"stdio","state":"ready"}})
        }
        _ => {
            value.get("id")?;
            return Some(
                json!({"jsonrpc":"2.0","id":value["id"],"error":{"code":-32601,"message":"Unsupported fixture request"}}),
            );
        }
    };
    Some(json!({"jsonrpc":"2.0","id":value["id"],"result":result}))
}

pub fn serve() -> bool {
    use std::io::{BufRead, Read, Write};
    if !std::env::args_os().nth(1).is_some_and(|arg| arg == ARG) {
        return false;
    }
    let mut input = std::io::stdin().lock();
    let mut output = std::io::stdout().lock();
    let mut phase = Phase::Start;
    loop {
        let mut line = Vec::new();
        if !input
            .by_ref()
            .take(LIMIT as u64)
            .read_until(b'\n', &mut line)
            .is_ok_and(|size| size > 0)
            || !line.ends_with(b"\n")
        {
            break;
        }
        let Ok(value) = serde_json::from_slice::<Value>(&line) else {
            break;
        };
        if let Some(reply) = handle(&value, &mut phase) {
            if writeln!(output, "{reply}")
                .and_then(|_| output.flush())
                .is_err()
            {
                break;
            }
        }
    }
    true
}

#[cfg(test)]
#[test]
fn fixture_accepts_only_its_declared_operation() {
    let mut phase = Phase::Start;
    assert!(handle(
        &json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
        &mut phase
    )
    .unwrap()
    .get("error")
    .is_some());
    assert!(handle(
        &json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        &mut phase
    )
    .is_none());
    assert!(phase == Phase::Start);
    let handshake = handle(
        &json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":VERSION}}),
        &mut phase,
    )
    .unwrap();
    assert_eq!(handshake["result"]["protocolVersion"], VERSION);
    handle(
        &json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        &mut phase,
    );
    assert!(handle(&json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"read_file","arguments":{"path":"/"}}}),&mut phase).unwrap().get("error").is_some());
    let status = handle(
        &json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"fixture_status","arguments":{}}}),
        &mut phase,
    )
    .unwrap();
    assert_eq!(status["result"]["structuredContent"]["state"], "ready");
}

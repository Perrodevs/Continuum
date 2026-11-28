use reqwest::{Client, StatusCode};
use serde_json::{json, Value};
use std::time::Duration;
use url::{Host, Url};

pub const MODERN: &str = "2026-07-28";
const LEGACY: &str = "2025-11-25";
const MAX_BODY: usize = 128 * 1024;

#[derive(Clone)]
pub struct Session {
    pub protocol: String,
    endpoint: Option<Url>,
    session_id: Option<reqwest::header::HeaderValue>,
}

pub fn legacy_fixture() -> Session {
    Session {
        protocol: LEGACY.into(),
        endpoint: None,
        session_id: None,
    }
}

pub fn endpoint(input: &str) -> Result<Url, &'static str> {
    let url = Url::parse(input).map_err(|_| "Enter a valid MCP endpoint.")?;
    let loopback = match url.host() {
        Some(Host::Ipv4(ip)) => ip.is_loopback(),
        Some(Host::Ipv6(ip)) => ip.is_loopback(),
        _ => false,
    };
    if url.scheme() != "http"
        || !loopback
        || url.port().is_none()
        || url.port().is_some_and(|port| port < 1024)
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || !url.path().split('/').all(|part| {
            part.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        })
    {
        return Err("Use a numeric loopback HTTP URL with an explicit unprivileged port and a simple path, without credentials or query parameters.");
    }
    Ok(url)
}

pub fn client() -> Result<Client, String> {
    Client::builder()
        .no_proxy()
        .retry(reqwest::retry::never())
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(3))
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|_| "Cannot initialize the MCP HTTP transport.".into())
}

fn message(id: Option<&str>, method: &str, mut params: Value, protocol: &str) -> Value {
    if protocol == MODERN {
        params["_meta"] = json!({
            "io.modelcontextprotocol/protocolVersion":MODERN,
            "io.modelcontextprotocol/clientInfo":{"name":"Continuum","version":env!("CARGO_PKG_VERSION")},
            "io.modelcontextprotocol/clientCapabilities":{}
        });
    }
    let mut value = json!({"jsonrpc":"2.0","method":method,"params":params});
    if let Some(id) = id {
        value["id"] = json!(id);
    }
    value
}

struct Reply {
    body: Value,
    status: StatusCode,
    session: Option<reqwest::header::HeaderValue>,
}

async fn post(
    client: &Client,
    session: &Session,
    wire: &Value,
    authorization: Option<&reqwest::header::HeaderValue>,
) -> Result<Reply, String> {
    let url = session.endpoint.as_ref().ok_or("Missing MCP endpoint.")?;
    let method = wire["method"].as_str().ok_or("Invalid MCP request.")?;
    let mut request = client
        .post(url.clone())
        .header("Accept", "application/json, text/event-stream")
        .header("MCP-Protocol-Version", &session.protocol)
        .header("Mcp-Method", method);
    if let Some(token) = authorization {
        if url.as_str() != super::github::MCP_ENDPOINT {
            return Err("MCP credentials cannot be forwarded to this endpoint.".into());
        }
        request = request
            .header(reqwest::header::AUTHORIZATION, token)
            .header("X-MCP-Readonly", "true");
    }
    if method == "tools/call" {
        request = request.header(
            "Mcp-Name",
            wire["params"]["name"]
                .as_str()
                .ok_or("Invalid tool name.")?,
        );
    }
    if let Some(id) = &session.session_id {
        request = request.header("Mcp-Session-Id", id);
    }
    let mut response = request.json(wire).send().await.map_err(|error| {
        if error.is_timeout() {
            "MCP transport timed out."
        } else {
            "MCP server disconnected or could not be reached."
        }
    })?;
    let status = response.status();
    if matches!(status, StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) {
        return Err(if authorization.is_some() {
            if status == StatusCode::UNAUTHORIZED {
                "GitHub credential expired, invalid or revoked."
            } else {
                "GitHub MCP rejected this credential or repository permission."
            }
        } else {
            "Authentication required. Local endpoints do not receive credentials."
        }
        .into());
    }
    if status.is_redirection() {
        return Err("MCP endpoint redirects are blocked.".into());
    }
    let session = response
        .headers()
        .get("Mcp-Session-Id")
        .filter(|value| {
            !value.is_empty() && value.as_bytes().len() <= 255 && value.to_str().is_ok()
        })
        .cloned();
    if wire.get("id").is_none() && status == StatusCode::ACCEPTED {
        return Ok(Reply {
            body: Value::Null,
            status,
            session,
        });
    }
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("");
    let stream = content_type == "text/event-stream";
    if !stream && content_type != "application/json" {
        return Ok(Reply {
            body: Value::Null,
            status,
            session,
        });
    }
    if response
        .content_length()
        .is_some_and(|size| size > MAX_BODY as u64)
    {
        return Err("MCP response exceeded the size limit.".into());
    }
    let mut bytes = Vec::new();
    let mut received = 0;
    let mut event = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| {
        if e.is_timeout() {
            "MCP transport timed out."
        } else {
            "MCP response was interrupted."
        }
    })? {
        received += chunk.len();
        if received > MAX_BODY {
            return Err("MCP response exceeded the size limit.".into());
        }
        if !stream {
            bytes.extend_from_slice(&chunk);
            continue;
        }
        for piece in chunk.split_inclusive(|byte| *byte == b'\n') {
            bytes.extend_from_slice(piece);
            if bytes.last() != Some(&b'\n') {
                continue;
            }
            let line = bytes.strip_suffix(b"\n").unwrap_or(&bytes);
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            if line.is_empty() && !event.is_empty() {
                let value: Value =
                    serde_json::from_slice(&event).map_err(|_| "Invalid MCP event.")?;
                if value.get("id").is_some() && value["id"] == wire["id"] {
                    return Ok(Reply {
                        body: value,
                        status,
                        session,
                    });
                }
                event.clear();
            } else if let Some(data) = line.strip_prefix(b"data:") {
                event.extend_from_slice(data.strip_prefix(b" ").unwrap_or(data));
                event.push(b'\n');
            }
            bytes.clear();
        }
    }
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok(Reply {
        body,
        status,
        session,
    })
}

fn result(body: Value, id: &str) -> Result<Value, String> {
    if body["jsonrpc"] != "2.0" || body["id"] != id {
        return Err("MCP response did not match the request.".into());
    }
    if body.get("error").is_some() {
        return Err("MCP server returned an RPC error.".into());
    }
    body.get("result")
        .cloned()
        .ok_or_else(|| "Missing MCP result.".into())
}

pub async fn discover(client: &Client, address: Option<&str>) -> Result<Session, String> {
    negotiate(client, address.map(endpoint).transpose()?, None).await
}

pub async fn discover_github(
    client: &Client,
    token: &reqwest::header::HeaderValue,
) -> Result<Session, String> {
    let address =
        Url::parse(super::github::MCP_ENDPOINT).map_err(|_| "Invalid GitHub MCP endpoint.")?;
    negotiate(client, Some(address), Some(token)).await
}

async fn negotiate(
    client: &Client,
    address: Option<Url>,
    token: Option<&reqwest::header::HeaderValue>,
) -> Result<Session, String> {
    let mut session = Session {
        protocol: MODERN.into(),
        endpoint: address,
        session_id: None,
    };
    if session.endpoint.is_none() {
        return Ok(session);
    }
    let id = uuid::Uuid::new_v4().to_string();
    let probe = post(
        client,
        &session,
        &message(Some(&id), "server/discover", json!({}), MODERN),
        token,
    )
    .await?;
    if probe.status.is_success() && probe.body.get("result").is_some() {
        let data = result(probe.body, &id)?;
        if !data["capabilities"]["tools"].is_object() {
            return Err("MCP server does not advertise tools.".into());
        }
        return Ok(session);
    }
    let rpc_error = probe.body["jsonrpc"] == "2.0" && probe.body["id"] == id;
    let code = probe.body["error"]["code"].as_i64();
    let http_legacy =
        matches!(probe.status.as_u16(), 400 | 404 | 405 | 422) && code != Some(-32022);
    let rpc_legacy = rpc_error
        && (code == Some(-32601)
            || code == Some(-32022)
                && probe.body["error"]["data"]["supported"]
                    .as_array()
                    .is_some_and(|items| {
                        items.iter().any(|item| {
                            matches!(item.as_str(), Some(LEGACY | "2025-06-18" | "2025-03-26"))
                        })
                    }));
    if !http_legacy && !rpc_legacy {
        return Err("No supported MCP protocol could be negotiated.".into());
    }
    session.protocol = LEGACY.into();
    let initialized = post(client, &session, &message(Some(&id), "initialize",
        json!({"protocolVersion":LEGACY,"capabilities":{},"clientInfo":{"name":"Continuum","version":env!("CARGO_PKG_VERSION")}}), LEGACY),token).await?;
    if !initialized.status.is_success() {
        return Err("MCP initialization failed.".into());
    }
    let data = result(initialized.body, &id)?;
    let version = data["protocolVersion"]
        .as_str()
        .filter(|version| matches!(*version, LEGACY | "2025-06-18" | "2025-03-26"))
        .ok_or("Unsupported MCP protocol version.")?;
    if !data["capabilities"]["tools"].is_object() {
        return Err("MCP server does not advertise tools.".into());
    }
    session.protocol = version.into();
    session.session_id = initialized.session;
    let notification = post(
        client,
        &session,
        &message(None, "notifications/initialized", json!({}), version),
        token,
    )
    .await?;
    if notification.status != StatusCode::ACCEPTED {
        return Err("MCP server rejected initialization confirmation.".into());
    }
    Ok(session)
}

pub async fn close(client: &Client, session: &Session) {
    if let (Some(endpoint), Some(id)) = (&session.endpoint, &session.session_id) {
        if endpoint.as_str() == super::github::MCP_ENDPOINT {
            return;
        }
        let _ = client
            .delete(endpoint.clone())
            .header("MCP-Protocol-Version", &session.protocol)
            .header("Mcp-Session-Id", id)
            .timeout(Duration::from_secs(2))
            .send()
            .await;
    }
}

pub async fn call(
    client: &Client,
    session: &Session,
    counter: &std::sync::atomic::AtomicU32,
    method: &str,
    params: Value,
    id: &str,
) -> Result<Value, String> {
    let wire = message(Some(id), method, params, &session.protocol);
    let body = if session.endpoint.is_some() {
        let reply = post(client, session, &wire, None).await?;
        if !reply.status.is_success() {
            return Err("MCP server rejected the request or ended its session.".into());
        }
        reply.body
    } else {
        super::reference::dispatch(counter, wire).await
    };
    result(body, id)
}

pub async fn call_github(
    client: &Client,
    session: &Session,
    token: &reqwest::header::HeaderValue,
    method: &str,
    params: Value,
) -> Result<Value, String> {
    let id = uuid::Uuid::new_v4().to_string();
    let wire = message(Some(&id), method, params, &session.protocol);
    let reply = post(client, session, &wire, Some(token)).await?;
    if !reply.status.is_success() {
        return Err("GitHub MCP request failed.".into());
    }
    result(reply.body, &id)
}

pub async fn cancel(client: &Client, session: &Session, id: &str) {
    if session.endpoint.is_some() {
        let notification = message(
            None,
            "notifications/cancelled",
            json!({"requestId":id,"reason":"Client stopped waiting"}),
            &session.protocol,
        );
        let _ = tokio::time::timeout(
            Duration::from_secs(1),
            post(client, session, &notification, None),
        )
        .await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_numeric_loopback_unprivileged_endpoints_are_allowed() {
        for addr in ["http://127.0.0.1:4888/mcp", "http://[::1]:4888/mcp"] {
            assert!(endpoint(addr).is_ok());
        }
        for addr in [
            "http://localhost:4888/mcp",
            "http://169.254.169.254:4888/mcp",
            "http://user:pass@127.0.0.1:4888/mcp",
            "http://127.0.0.1:4888/mcp?token=x",
            "http://127.0.0.1:80/mcp",
            "https://example.com/mcp",
            "http://127.0.0.1:4888/a%2fb",
        ] {
            assert!(endpoint(addr).is_err(), "{addr}");
        }
    }

    #[tokio::test]
    async fn authentication_header_cannot_reach_a_loopback_mcp_endpoint() {
        let session = Session {
            protocol: MODERN.into(),
            session_id: None,
            endpoint: Some(endpoint("http://127.0.0.1:1234/mcp").unwrap()),
        };
        let auth = super::super::github::auth_header(b"synthetic").unwrap();
        assert_eq!(
            post(
                &client().unwrap(),
                &session,
                &message(Some("test"), "tools/list", json!({}), MODERN),
                Some(&auth)
            )
            .await
            .err()
            .unwrap(),
            "MCP credentials cannot be forwarded to this endpoint."
        );
    }

    #[test]
    fn rpc_results_are_bound_to_the_request() {
        assert!(result(json!({"jsonrpc":"2.0","id":"wrong","result":{}}), "current").is_err());
        assert!(result(
            json!({"jsonrpc":"2.0","id":"current","error":{"code":-32602}}),
            "current"
        )
        .is_err());
    }
    #[derive(Clone, Copy)]
    enum Mode {
        Modern,
        Legacy,
        TooLarge,
        Redirect,
        DropAfterDispatch,
        ApprovalLifecycle,
    }

    fn fixture(mode: Mode) -> (String, std::thread::JoinHandle<usize>) {
        use std::{
            io::{BufRead, BufReader, Read, Write},
            net::TcpListener,
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let limit = match mode {
            Mode::Legacy => 5,
            Mode::Modern | Mode::DropAfterDispatch => 3,
            Mode::ApprovalLifecycle => 5,
            _ => 1,
        };
        let thread = std::thread::spawn(move || {
            for step in 0..limit {
                let (mut socket, _) = listener.accept().unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                let mut reader = BufReader::new(&socket);
                let mut line = String::new();
                let mut headers = std::collections::BTreeMap::new();
                reader.read_line(&mut line).unwrap();
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    if line.trim().is_empty() {
                        break;
                    }
                    let (name, value) = line.split_once(':').unwrap();
                    headers.insert(name.to_ascii_lowercase(), value.trim().to_owned());
                }
                let mut bytes = vec![
                    0;
                    headers
                        .get("content-length")
                        .map(|n| n.parse().unwrap())
                        .unwrap_or(0)
                ];
                reader.read_exact(&mut bytes).unwrap();
                let rpc: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
                assert!(!headers.contains_key("authorization"));
                assert!(!headers.contains_key("cookie"));
                let ok = |result: Value| {
                    json!({"jsonrpc":"2.0","id":rpc["id"],"result":result}).to_string()
                };
                let mut content_type = "application/json";
                let (status, extra, body) = match mode {
                    Mode::Redirect => (
                        "307 Temporary Redirect",
                        "Location: http://192.0.2.1:8765/mcp\r\n",
                        String::new(),
                    ),
                    Mode::TooLarge => ("200 OK", "", "x".repeat(MAX_BODY + 1)),
                    Mode::Modern | Mode::DropAfterDispatch | Mode::ApprovalLifecycle => {
                        assert_eq!(headers.get("mcp-protocol-version").unwrap(), MODERN);
                        assert_eq!(
                            headers.get("mcp-method").unwrap(),
                            rpc["method"].as_str().unwrap()
                        );
                        assert_eq!(
                            rpc["params"]["_meta"]["io.modelcontextprotocol/protocolVersion"],
                            MODERN
                        );
                        match rpc["method"].as_str().unwrap() {
                            "server/discover" => {
                                assert!(step == 0 || matches!(mode, Mode::ApprovalLifecycle) && step == 2);
                                ("200 OK", "", ok(json!({"capabilities":{"tools":{}}})))
                            }
                            "tools/list" => {
                                assert!(step == 1 || matches!(mode, Mode::ApprovalLifecycle) && step == 3);
                                let mut listing = crate::tools::reference::listing();
                                if matches!(mode, Mode::ApprovalLifecycle) {
                                    listing["tools"].as_array_mut().unwrap().push(json!({
                                        "name":"unsupported_report","inputSchema":{
                                            "type":"object","properties":{"name":{"type":"string","pattern":"^a"}}
                                        }
                                    }));
                                }
                                ("200 OK", "", ok(listing))
                            }
                            "tools/call" => {
                                assert_eq!(step, if matches!(mode, Mode::ApprovalLifecycle) {4} else {2});
                                assert_eq!(rpc["method"], "tools/call");
                                assert_eq!(headers.get("mcp-name").unwrap(), "counter_read");
                                if matches!(mode, Mode::DropAfterDispatch) {
                                    break;
                                }
                                content_type = "text/event-stream";
                                (
                                    "200 OK",
                                    "",
                                    format!(
                                        ": metadata\r\n\r\ndata: {}\r\n\r\n",
                                        ok(
                                            json!({"resultType":"complete","content":[],"structuredContent":{"counter":0}})
                                        )
                                    ),
                                )
                            }
                            _ => panic!("unexpected fixture method"),
                        }
                    }
                    Mode::Legacy => match step {
                        0 => ("200 OK", "", json!({"jsonrpc":"2.0","id":rpc["id"],"error":{"code":-32601,"message":"Method not found"}}).to_string()),
                        1 => {
                            assert_eq!(rpc["method"], "initialize");
                            (
                                "200 OK",
                                "Mcp-Session-Id: disposable\r\n",
                                ok(json!({"protocolVersion":LEGACY,"capabilities":{"tools":{}}})),
                            )
                        }
                        2 => {
                            assert_eq!(rpc["method"], "notifications/initialized");
                            assert_eq!(headers.get("mcp-session-id").unwrap(), "disposable");
                            ("202 Accepted", "", String::new())
                        }
                        3 => {
                            assert_eq!(rpc["method"], "tools/list");
                            assert_eq!(headers.get("mcp-session-id").unwrap(), "disposable");
                            ("200 OK", "", ok(crate::tools::reference::listing()))
                        }
                        _ => {
                            assert!(line.starts_with("DELETE "));
                            assert_eq!(headers.get("mcp-session-id").unwrap(), "disposable");
                            ("200 OK", "", String::new())
                        }
                    },
                };
                write!(socket,"HTTP/1.1 {status}\r\nConnection: close\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n{extra}\r\n",body.len()).unwrap();
                if !matches!(mode, Mode::TooLarge) {
                    socket.write_all(body.as_bytes()).unwrap();
                }
            }
            limit
        });
        (format!("http://{addr}/mcp"), thread)
    }

    #[tokio::test]
    async fn real_streamable_http_negotiates_and_handles_json_sse_and_disconnect() {
        let client = client().unwrap();
        let counter = std::sync::atomic::AtomicU32::new(0);
        let (address, server) = fixture(Mode::Modern);
        let session = discover(&client, Some(&address)).await.unwrap();
        assert_eq!(session.protocol, MODERN);
        assert_eq!(
            call(&client, &session, &counter, "tools/list", json!({}), "list")
                .await
                .unwrap()["tools"]
                .as_array()
                .unwrap()
                .len(),
            3
        );
        let result = call(
            &client,
            &session,
            &counter,
            "tools/call",
            json!({"name":"counter_read","arguments":{}}),
            "read",
        )
        .await
        .unwrap();
        assert_eq!(result["structuredContent"]["counter"], 0);
        assert_eq!(server.join().unwrap(), 3);
    }

    #[tokio::test]
    async fn legacy_session_confirms_initialization_and_sends_delete_on_disconnect() {
        let (address, server) = fixture(Mode::Legacy);
        let client = client().unwrap();
        let session = discover(&client, Some(&address)).await.unwrap();
        assert_eq!(session.protocol, LEGACY);
        call(
            &client,
            &session,
            &Default::default(),
            "tools/list",
            json!({}),
            "list",
        )
        .await
        .unwrap();
        close(&client, &session).await;
        assert_eq!(server.join().unwrap(), 5);
    }

    #[tokio::test]
    async fn oversized_bodies_and_redirects_fail_before_discovery() {
        let client = client().unwrap();
        for (mode, diagnostic) in [(Mode::TooLarge, "size limit"), (Mode::Redirect, "redirect")] {
            let (address, server) = fixture(mode);
            assert!(discover(&client, Some(&address))
                .await
                .err()
                .unwrap()
                .contains(diagnostic));
            assert_eq!(server.join().unwrap(), 1);
        }
    }

    #[tokio::test]
    async fn loopback_catalog_refresh_requires_fresh_approval_and_preserves_receipts() {
        use crate::{db::Database, tools::Manager};
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("approval.sqlite3");
        let (address, server) = fixture(Mode::ApprovalLifecycle);
        let db = Database::open(&path).unwrap();
        let session = crate::chat::create(&db, "chat", None).unwrap();
        let manager = Manager::new().unwrap();
        let id = manager.add(&db, "Disposable catalog", &address).unwrap();
        manager.connect(&db, &id).await.unwrap();

        let catalog = manager.catalog(&db, Some(session)).unwrap();
        let status = manager
            .integrations(&db)
            .unwrap()
            .into_iter()
            .find(|entry| entry.id == id)
            .unwrap();
        assert_eq!(
            (status.tool_count, status.excluded_tools),
            (catalog.len(), 1)
        );
        assert!(!catalog.iter().any(|tool| tool.name == "unsupported_report"));
        let read = format!("{id}:counter_read");
        let stale = manager.propose(&db, session, &read, json!({})).unwrap();
        manager.connect(&db, &id).await.unwrap();
        assert_eq!(manager.history(&db, session).unwrap()[0].state, "revoked");
        assert!(manager
            .execute(&db, &stale.id, &stale.digest, json!({}))
            .await
            .is_err());

        let fresh = manager.propose(&db, session, &read, json!({})).unwrap();
        assert_ne!(fresh.digest, stale.digest);
        assert!(manager
            .execute(&db, &fresh.id, &stale.digest, json!({}))
            .await
            .is_err());
        let result = manager
            .execute(&db, &fresh.id, &fresh.digest, json!({}))
            .await
            .unwrap();
        assert_eq!(result.status, "completed");
        assert_eq!(
            serde_json::from_str::<Value>(&result.untrusted_text.unwrap()).unwrap()["structured"]
                ["counter"],
            0
        );
        assert!(manager
            .execute(&db, &fresh.id, &fresh.digest, json!({}))
            .await
            .is_err());
        manager.configure(&db, &id, "disconnect").await.unwrap();
        assert!(manager.catalog(&db, Some(session)).unwrap().is_empty());
        assert_eq!(server.join().unwrap(), 5);

        drop(manager);
        drop(db);
        let db = Database::open(&path).unwrap();
        let manager = Manager::new().unwrap();
        assert!(manager.catalog(&db, Some(session)).unwrap().is_empty());
        let history = manager.history(&db, session).unwrap();
        assert_eq!(
            (history[0].id.as_str(), history[0].state.as_str()),
            (fresh.id.as_str(), "completed")
        );
        assert_eq!(
            (history[1].id.as_str(), history[1].state.as_str()),
            (stale.id.as_str(), "revoked")
        );
    }

    #[tokio::test]
    async fn external_disconnect_after_dispatch_is_unknown_and_never_retried() {
        use crate::{db::Database, tools::Manager};
        let (address, server) = fixture(Mode::DropAfterDispatch);
        let db = Database::open(std::path::Path::new(":memory:")).unwrap();
        let session = crate::chat::create(&db, "chat", None).unwrap();
        let manager = Manager::new().unwrap();
        let id = manager.add(&db, "Disposable fixture", &address).unwrap();
        manager.connect(&db, &id).await.unwrap();
        let proposal = manager
            .propose(&db, session, &format!("{id}:counter_read"), json!({}))
            .unwrap();
        let result = manager
            .execute(
                &db,
                &proposal.id,
                &proposal.digest,
                proposal.arguments.clone(),
            )
            .await
            .unwrap();
        assert_eq!(result.status, "outcome_unknown");
        assert!(manager.catalog(&db, Some(session)).unwrap().is_empty());
        assert!(manager
            .integrations(&db)
            .unwrap()
            .iter()
            .any(|integration| integration.id == id && integration.status == "error"));
        assert!(manager
            .execute(&db, &proposal.id, &proposal.digest, proposal.arguments)
            .await
            .is_err());
        assert_eq!(server.join().unwrap(), 3);
    }
}

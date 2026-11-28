use crate::{db::Result, tools::credentials::Keychain};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio_util::sync::CancellationToken;
use zeroize::Zeroizing;

const CREDENTIAL: &str = "telegram-remote-control";
const API: &str = "https://api.telegram.org";
const MAX_RESPONSE: usize = 128 * 1024;
const MAX_AGE_SECONDS: i64 = 120;
const POLL_SECONDS: u64 = 15;
const MAX_RECONNECT_RETRIES: u32 = 30;
const MAX_RECONNECT_DELAY_SECONDS: u64 = 60;
const NETWORK_ERROR: &str = "Cannot reach Telegram.";
const INTERRUPTED_REPLY: &str = "Telegram response was interrupted.";
const TEMPORARY_SERVICE_ERROR: &str = "Telegram is temporarily unavailable.";
const UNCONFIRMED_DELIVERY: &str =
    "The last Telegram reply was not confirmed. The command may already have taken effect.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Status,
    StopChat,
    Help,
}

#[derive(Clone, Serialize)]
pub struct Status {
    phase: &'static str,
    allow_stop: bool,
    diagnostic: Option<&'static str>,
}

struct Active {
    id: uuid::Uuid,
    cancel: CancellationToken,
    status: Status,
}

#[derive(Default)]
struct Control {
    active: Option<Active>,
    error: Option<&'static str>,
}

pub struct Manager {
    keychain: Keychain,
    control: Mutex<Control>,
}

struct Credentials {
    user: i64,
    token: Zeroizing<String>,
}

pub struct Worker {
    id: uuid::Uuid,
    cancel: CancellationToken,
    account: Credentials,
    client: reqwest::Client,
    origin: String,
}

impl Manager {
    pub fn new(service: &str) -> Self {
        Self {
            keychain: Keychain::new(service),
            control: Mutex::new(Control::default()),
        }
    }

    pub fn status(&self) -> Result<Status> {
        let control = self
            .control
            .lock()
            .map_err(|_| "Telegram state unavailable.")?;
        Ok(control.active.as_ref().map_or(
            Status {
                phase: if control.error.is_some() {
                    "error"
                } else {
                    "stopped"
                },
                allow_stop: false,
                diagnostic: control.error,
            },
            |active| active.status.clone(),
        ))
    }

    pub fn save(&self, user: i64, token: &str) -> Result<()> {
        if user <= 0 || !valid_token(token) {
            return Err("Enter a positive Telegram user ID and a valid BotFather token.".into());
        }
        let mut control = self
            .control
            .lock()
            .map_err(|_| "Telegram state unavailable.")?;
        if control.active.is_some() {
            return Err("Stop Telegram before replacing its credential.".into());
        }
        let encoded = Zeroizing::new(format!("{user}\n{token}"));
        self.keychain.write(CREDENTIAL, encoded.as_bytes())?;
        control.error = None;
        Ok(())
    }

    pub fn forget(&self) -> Result<()> {
        let mut control = self
            .control
            .lock()
            .map_err(|_| "Telegram state unavailable.")?;
        if control.active.is_some() {
            return Err("Wait for Telegram to stop before removing its credential.".into());
        }
        self.keychain.delete(CREDENTIAL)?;
        control.error = None;
        Ok(())
    }

    pub fn start(&self, allow_stop: bool) -> Result<Worker> {
        let mut control = self
            .control
            .lock()
            .map_err(|_| "Telegram state unavailable.")?;
        if control.active.is_some() {
            return Err("Telegram is already listening or stopping.".into());
        }
        let raw = self.keychain.read(CREDENTIAL)?;
        let account = decode(&raw)?;
        let client = reqwest::Client::builder()
            .https_only(true)
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(5))
            .build()
            .map_err(|_| "Could not initialize the Telegram connection.")?;
        let id = uuid::Uuid::new_v4();
        let cancel = CancellationToken::new();
        control.error = None;
        control.active = Some(Active {
            id,
            cancel: cancel.clone(),
            status: Status {
                phase: "connecting",
                allow_stop,
                diagnostic: None,
            },
        });
        Ok(Worker {
            id,
            cancel,
            account,
            client,
            origin: API.into(),
        })
    }

    pub fn stop(&self) -> Result<()> {
        if let Some(active) = self
            .control
            .lock()
            .map_err(|_| "Telegram state unavailable.")?
            .active
            .as_mut()
        {
            active.status.phase = "stopping";
            active.cancel.cancel();
        }
        Ok(())
    }

    fn dispatch(
        &self,
        id: uuid::Uuid,
        command: Command,
        handle: &impl Fn(Command) -> &'static str,
    ) -> Option<&'static str> {
        let control = self.control.lock().ok()?;
        let active = control
            .active
            .as_ref()
            .filter(|active| active.id == id && !active.cancel.is_cancelled())?;
        Some(match command {
            Command::Help => "Commands: /status, /stopchat, /help.",
            Command::StopChat if !active.status.allow_stop => {
                "Remote Chat cancellation is disabled."
            }
            _ => handle(command),
        })
    }

    pub async fn run(&self, worker: Worker, handle: impl Fn(Command) -> &'static str) {
        let id = worker.id;
        let cancel = worker.cancel.clone();
        let result = tokio::select! {
            biased;
            _ = cancel.cancelled() => Ok(()),
            result = worker.listen(
                |phase, diagnostic| {
                    if let Ok(mut control) = self.control.lock() {
                        if let Some(active) = control.active.as_mut().filter(|active| active.id == id && !active.cancel.is_cancelled()) {
                            active.status.phase = phase;
                            active.status.diagnostic = diagnostic;
                        }
                    }
                },
                |command| self.dispatch(id, command, &handle),
            ) => result,
        };
        if let Ok(mut control) = self.control.lock() {
            if control
                .active
                .as_ref()
                .is_some_and(|active| active.id == id)
            {
                control.active = None;
                control.error = result.err();
            }
        }
    }
}

fn valid_token(token: &str) -> bool {
    let Some((id, secret)) = token.split_once(':') else {
        return false;
    };
    !id.is_empty()
        && id.len() <= 20
        && id.bytes().all(|b| b.is_ascii_digit())
        && (25..=80).contains(&secret.len())
        && secret
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
}

fn decode(raw: &[u8]) -> Result<Credentials> {
    let (user, token) = std::str::from_utf8(raw)
        .ok()
        .and_then(|value| value.split_once('\n'))
        .ok_or("Telegram credential is invalid. Pair it again.")?;
    let user = user
        .parse::<i64>()
        .ok()
        .filter(|id| *id > 0)
        .ok_or("Telegram user ID is invalid. Pair it again.")?;
    if !valid_token(token) {
        return Err("Telegram token is invalid. Pair it again.".into());
    }
    Ok(Credentials {
        user,
        token: Zeroizing::new(token.to_owned()),
    })
}

fn now_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs() as i64)
}

fn authorized_command(update: &Value, owner: i64, paired_at: i64, now: i64) -> Option<Command> {
    let msg = update.get("message")?;
    let date = msg.get("date")?.as_i64()?;
    if msg["chat"]["type"] != "private"
        || msg["chat"]["id"].as_i64() != Some(owner)
        || msg["from"]["id"].as_i64() != Some(owner)
        || msg["from"]["is_bot"].as_bool() != Some(false)
        || msg.get("forward_origin").is_some()
        || msg.get("via_bot").is_some()
        || msg.get("sender_chat").is_some()
        || msg.get("message_thread_id").is_some()
        || msg.get("business_connection_id").is_some()
        || date <= paired_at
        || !(0..=MAX_AGE_SECONDS).contains(&now.saturating_sub(date))
    {
        return None;
    }
    match msg["text"].as_str()?.trim() {
        "/status" => Some(Command::Status),
        "/stopchat" => Some(Command::StopChat),
        "/help" | "/start" => Some(Command::Help),
        _ => None,
    }
}

fn consume_offset(offset: &mut i64, update: &Value) -> bool {
    let Some(id) = update["update_id"]
        .as_i64()
        .filter(|id| *id >= *offset && *id < i64::MAX)
    else {
        return false;
    };
    *offset = id + 1;
    true
}

fn transient(error: &str) -> bool {
    matches!(
        error,
        NETWORK_ERROR | INTERRUPTED_REPLY | TEMPORARY_SERVICE_ERROR
    )
}

fn reconnect_delay(error: &str, failures: u32) -> Option<Duration> {
    (transient(error) && failures < MAX_RECONNECT_RETRIES).then(|| {
        Duration::from_secs(
            2_u64
                .saturating_pow(failures + 1)
                .min(MAX_RECONNECT_DELAY_SECONDS),
        )
    })
}

impl Worker {
    async fn request(
        &self,
        method: &str,
        payload: Value,
        timeout: u64,
    ) -> std::result::Result<Value, &'static str> {
        let address = Zeroizing::new(format!(
            "{}/bot{}/{method}",
            self.origin,
            self.account.token.as_str()
        ));
        let mut reply = self
            .client
            .post(address.as_str())
            .json(&payload)
            .timeout(Duration::from_secs(timeout))
            .send()
            .await
            .map_err(|_| NETWORK_ERROR)?;
        match reply.status().as_u16() {
            401 | 403 => return Err("Telegram rejected the bot credential or the destination."),
            409 => return Err("The bot already has a webhook or another polling client."),
            429 => return Err("Telegram rate limit reached. Start listening again later."),
            500 | 502 | 503 | 504 => return Err(TEMPORARY_SERVICE_ERROR),
            200 => (),
            _ => return Err("Telegram returned an unexpected HTTP status."),
        }
        let mut body = Vec::new();
        while let Some(chunk) = reply.chunk().await.map_err(|_| INTERRUPTED_REPLY)? {
            if body.len().saturating_add(chunk.len()) > MAX_RESPONSE {
                return Err("Telegram response exceeded the size limit.");
            }
            body.extend_from_slice(&chunk);
        }
        let mut value: Value =
            serde_json::from_slice(&body).map_err(|_| "Invalid Telegram response.")?;
        if value["ok"] != true {
            return Err("Telegram did not confirm the request.");
        }
        Ok(value["result"].take())
    }

    async fn updates(
        &self,
        offset: i64,
        timeout: u64,
        limit: usize,
    ) -> std::result::Result<Vec<Value>, &'static str> {
        let value = self.request("getUpdates", json!({
            "offset": offset, "timeout": timeout, "limit": limit, "allowed_updates": ["message"],
        }), timeout + 8).await?;
        let Value::Array(mut updates) = value else {
            return Err("Invalid Telegram updates.");
        };
        if updates.len() > limit
            || updates.iter().any(|item| {
                !item["update_id"]
                    .as_i64()
                    .is_some_and(|id| (0..i64::MAX).contains(&id))
            })
        {
            return Err("Invalid Telegram updates.");
        }
        updates.sort_by_key(|item| item["update_id"].as_i64());
        Ok(updates)
    }

    async fn updates_with_reconnect(
        &self,
        offset: i64,
        timeout: u64,
        limit: usize,
        reconnecting: impl Fn(),
    ) -> std::result::Result<Vec<Value>, &'static str> {
        let mut failures = 0;
        loop {
            match self.updates(offset, timeout, limit).await {
                Ok(updates) => return Ok(updates),
                Err(error) => {
                    let Some(delay) = reconnect_delay(error, failures) else {
                        return Err(error);
                    };
                    failures += 1;
                    reconnecting();
                    tokio::time::sleep(delay).await;
                }
            }
        }
    }

    async fn listen(
        &self,
        phase: impl Fn(&'static str, Option<&'static str>),
        handle: impl Fn(Command) -> Option<&'static str>,
    ) -> std::result::Result<(), &'static str> {
        let mut offset = 0;
        // Begin after the last queued update. Do not act on pending messages from a previous run.
        for update in self
            .updates_with_reconnect(-1, 0, 1, || phase("reconnecting", None))
            .await?
        {
            consume_offset(&mut offset, &update);
        }
        let started = now_seconds();
        let mut delivery_warning = None;
        phase("listening", delivery_warning);
        loop {
            let updates = self
                .updates_with_reconnect(offset, POLL_SECONDS, 10, || {
                    phase("reconnecting", delivery_warning);
                })
                .await?;
            phase("listening", delivery_warning);
            for update in updates {
                if consume_offset(&mut offset, &update) {
                    let Some(command) =
                        authorized_command(&update, self.account.user, started, now_seconds())
                    else {
                        continue;
                    };
                    let Some(reply) = handle(command) else {
                        return Ok(());
                    };
                    let result = self
                        .request(
                            "sendMessage",
                            json!({
                                "chat_id": self.account.user,
                                "text": reply,
                                "protect_content": true,
                            }),
                            8,
                        )
                        .await;
                    // The command was already dispatched. A lost reply must never cause a resend or redispatch.
                    delivery_warning = match result {
                        Ok(_) => None,
                        Err(error) if transient(error) => Some(UNCONFIRMED_DELIVERY),
                        Err(error) => return Err(error),
                    };
                    phase("listening", delivery_warning);
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            }
            // Prevent a misbehaving server from turning empty long polls into a busy loop.
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn update(id: i64, owner: i64, date: i64, command: &str) -> Value {
        json!({
            "update_id": id,
            "message": {
                "date": date, "text": command,
                "chat": {"type": "private", "id": owner},
                "from": {"id": owner, "is_bot": false},
            }
        })
    }

    #[test]
    fn stop_revokes_dispatch_and_per_run_opt_in_cannot_be_reused() {
        let manager = Manager::new("dev.posho.continuum.telegram.unit-fixture");
        let id = uuid::Uuid::new_v4();
        manager.control.lock().unwrap().active = Some(Active {
            id,
            cancel: CancellationToken::new(),
            status: Status {
                phase: "listening",
                allow_stop: false,
                diagnostic: None,
            },
        });
        let dispatch = |command| manager.dispatch(id, command, &|_| "invoked");
        assert_eq!(dispatch(Command::Status), Some("invoked"));
        assert_eq!(
            dispatch(Command::StopChat),
            Some("Remote Chat cancellation is disabled.")
        );
        manager.stop().unwrap();
        assert_eq!(manager.status().unwrap().phase, "stopping");
        assert_eq!(dispatch(Command::StopChat), None);
        manager.control.lock().unwrap().active = Some(Active {
            id: uuid::Uuid::new_v4(),
            cancel: CancellationToken::new(),
            status: Status {
                phase: "listening",
                allow_stop: true,
                diagnostic: None,
            },
        });
        assert_eq!(dispatch(Command::Status), None);
    }

    #[test]
    fn only_fresh_commands_from_the_exact_private_account_are_accepted() {
        let original = update(5, 400, 101, "/stopchat");
        assert_eq!(
            authorized_command(&original, 400, 100, 102),
            Some(Command::StopChat)
        );
        assert_eq!(authorized_command(&original, 401, 100, 102), None);
        assert_eq!(authorized_command(&original, 400, 101, 102), None);
        assert_eq!(authorized_command(&original, 400, 100, 250), None);
        for (key, value) in [
            ("chat", json!({"type":"group","id":400})),
            ("from", json!({"id":401,"is_bot":false})),
            ("from", json!({"id":400,"is_bot":true})),
            ("forward_origin", json!({})),
            ("message_thread_id", json!(12)),
            ("sender_chat", json!({})),
            ("text", json!("/stopchat extra")),
            ("text", json!("/approve")),
        ] {
            let mut rejected = original.clone();
            rejected["message"][key] = value;
            assert_eq!(authorized_command(&rejected, 400, 100, 102), None, "{key}");
        }
    }

    #[test]
    fn credential_parser_only_accepts_the_fixed_token_format() {
        let synthetic = format!("400\n1:{}", "x".repeat(30));
        assert_eq!(decode(synthetic.as_bytes()).unwrap().user, 400);
        assert!(decode(b"400\n1:p/../../x").is_err());
        assert!(decode(b"0\n1:abcdefghijklmnopqrstuvwxyz").is_err());
    }

    #[test]
    fn reconnect_waits_are_bounded_and_apply_only_to_temporary_failures() {
        let delays: Vec<u64> = (0..MAX_RECONNECT_RETRIES)
            .map(|attempt| reconnect_delay(NETWORK_ERROR, attempt).unwrap().as_secs())
            .collect();
        assert_eq!(&delays[..6], &[2, 4, 8, 16, 32, 60]);
        assert_eq!(delays.iter().sum::<u64>(), 1_562);
        assert_eq!(reconnect_delay(NETWORK_ERROR, MAX_RECONNECT_RETRIES), None);
        for error in [
            "Telegram rejected the bot credential or the destination.",
            "The bot already has a webhook or another polling client.",
            "Telegram rate limit reached. Start listening again later.",
            "Invalid Telegram response.",
        ] {
            assert_eq!(reconnect_delay(error, 0), None);
        }
    }

    #[tokio::test]
    async fn polling_recovers_from_lost_reply_without_replaying_a_command() {
        use std::{
            io::{BufRead, BufReader, Read, Write},
            net::TcpListener,
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let fixture = std::thread::spawn(move || {
            for step in 0..8 {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut reader = BufReader::new(&mut stream);
                let mut route = String::new();
                reader.read_line(&mut route).unwrap();
                let mut len = 0;
                loop {
                    let mut header = String::new();
                    reader.read_line(&mut header).unwrap();
                    if header.trim().is_empty() {
                        break;
                    }
                    if let Some(value) = header.to_ascii_lowercase().strip_prefix("content-length:")
                    {
                        len = value.trim().parse().unwrap();
                    }
                }
                let mut body = vec![0; len];
                reader.read_exact(&mut body).unwrap();
                let body: Value = serde_json::from_slice(&body).unwrap();
                let (http, result) = match step {
                    0 => {
                        assert!(route.contains("/getUpdates "));
                        assert_eq!(body["offset"], -1);
                        assert_eq!(body["allowed_updates"], json!(["message"]));
                        ("503 Service Unavailable", Value::Null)
                    }
                    1 => {
                        assert!(route.contains("/getUpdates "));
                        assert_eq!(body["offset"], -1);
                        (
                            "200 OK",
                            json!([update(5, 400, now_seconds(), "/stopchat")]),
                        )
                    }
                    2 => {
                        assert!(route.contains("/getUpdates "));
                        assert_eq!(body["offset"], 6);
                        std::thread::sleep(Duration::from_secs(1));
                        let now = now_seconds();
                        (
                            "200 OK",
                            json!([
                                update(6, 400, now - 200, "/stopchat"),
                                update(7, 401, now, "/stopchat"),
                                update(8, 400, now, "/stopchat"),
                                update(8, 400, now, "/stopchat")
                            ]),
                        )
                    }
                    3 => {
                        assert!(route.contains("/sendMessage "));
                        assert_eq!(body["chat_id"], 400);
                        assert_eq!(body["text"], "fixture cancelled");
                        assert_eq!(body["protect_content"], true);
                        ("502 Bad Gateway", Value::Null)
                    }
                    4 => {
                        assert!(route.contains("/getUpdates "));
                        assert_eq!(body["offset"], 9);
                        ("503 Service Unavailable", Value::Null)
                    }
                    5 => {
                        assert!(route.contains("/getUpdates "));
                        assert_eq!(body["offset"], 9);
                        let now = now_seconds();
                        (
                            "200 OK",
                            json!([
                                update(8, 400, now, "/stopchat"),
                                update(9, 400, now, "/status")
                            ]),
                        )
                    }
                    6 => {
                        assert!(route.contains("/sendMessage "));
                        assert_eq!(body["chat_id"], 400);
                        assert_eq!(body["text"], "fixture status");
                        assert_eq!(body["protect_content"], true);
                        ("200 OK", json!({}))
                    }
                    _ => {
                        assert!(route.contains("/getUpdates "));
                        assert_eq!(body["offset"], 10);
                        ("409 Conflict", Value::Null)
                    }
                };
                let payload = json!({"ok": http == "200 OK", "result": result}).to_string();
                write!(
                    stream,
                    "HTTP/1.1 {http}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{payload}",
                    payload.len()
                )
                .unwrap();
            }
        });
        let worker = Worker {
            id: uuid::Uuid::new_v4(),
            cancel: CancellationToken::new(),
            account: Credentials {
                user: 400,
                token: Zeroizing::new(format!("1:{}", "x".repeat(30))),
            },
            client: reqwest::Client::builder().no_proxy().build().unwrap(),
            origin,
        };
        let commands = std::cell::RefCell::new(Vec::new());
        let statuses = std::cell::RefCell::new(Vec::new());
        let result = tokio::time::timeout(
            Duration::from_secs(15),
            worker.listen(
                |phase, diagnostic| statuses.borrow_mut().push((phase, diagnostic)),
                |command| {
                    commands.borrow_mut().push(command);
                    Some(match command {
                        Command::StopChat => "fixture cancelled",
                        Command::Status => "fixture status",
                        Command::Help => panic!("unexpected command"),
                    })
                },
            ),
        )
        .await
        .unwrap();
        assert_eq!(commands.into_inner(), [Command::StopChat, Command::Status]);
        let statuses = statuses.into_inner();
        assert_eq!(statuses.first(), Some(&("reconnecting", None)));
        assert!(statuses.contains(&("reconnecting", Some(UNCONFIRMED_DELIVERY))));
        assert_eq!(statuses.last(), Some(&("listening", None)));
        assert_eq!(
            result,
            Err("The bot already has a webhook or another polling client.")
        );
        fixture.join().unwrap();
    }
}

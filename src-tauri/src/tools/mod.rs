pub mod credentials;
mod github;
mod grants;
mod mcp;
mod reference;
mod registry;
mod stdio;
pub use stdio::serve as serve_stdio_fixture;

use crate::{
    db::{sql, Database, Result},
    integrity::digest,
    journal,
};
pub use github::{resource as github_resource, Transport as GitHubTransport};
pub use registry::{Descriptor, Selection};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    sync::{atomic::AtomicU32, Mutex},
    time::{Duration, Instant},
};
use tokio_util::sync::CancellationToken;

const MAX_INTEGRATIONS: i64 = 12;
const MAX_RESULT: usize = 8 * 1024;

#[derive(Clone, Serialize)]
pub struct Integration {
    id: String,
    name: String,
    endpoint: Option<String>,
    enabled: bool,
    status: String,
    protocol: Option<String>,
    tool_count: usize,
    excluded_tools: usize,
    discovery_ms: Option<u64>,
    error: Option<String>,
    resource: Option<String>,
    transport: Option<GitHubTransport>,
}

#[derive(Clone)]
struct Connected {
    session: mcp::Session,
    tools: Vec<Descriptor>,
    excluded_tools: usize,
    discovery_ms: u64,
    revision: String,
    github: Option<github::Config>,
}

pub struct Manager {
    client: reqwest::Client,
    connections: Mutex<BTreeMap<String, Connected>>,
    status: Mutex<BTreeMap<String, String>>,
    control: tokio::sync::Mutex<()>,
    active: Mutex<Option<Active>>,
    counter: AtomicU32,
    grants: Mutex<grants::Grants>,
    keychain: credentials::Keychain,
}

struct Active {
    id: String,
    session: i64,
    integration: String,
    cancel: CancellationToken,
}

struct ActiveGuard<'a>(&'a Mutex<Option<Active>>);

impl Drop for ActiveGuard<'_> {
    fn drop(&mut self) {
        if let Ok(mut active) = self.0.lock() {
            *active = None;
        }
    }
}

#[derive(Serialize)]
pub struct Proposal {
    id: String,
    digest: String,
    deadline_seconds: u64,
    tool: Descriptor,
    endpoint: Option<String>,
    arguments: Value,
    resource: Option<String>,
    can_grant: bool,
    session_granted: bool,
    schema_tokens_estimate: usize,
}

#[derive(Serialize)]
pub struct Activity {
    id: String,
    provider: String,
    tool: String,
    digest: String,
    state: String,
    argument_bytes: usize,
    duration_ms: Option<u64>,
    result_bytes: Option<usize>,
    error: Option<String>,
    checkpoint: Option<i64>,
    created_at: String,
}

#[derive(Serialize)]
pub struct Output {
    status: String,
    untrusted_text: Option<String>,
    truncated: bool,
    duration_ms: u64,
    error: Option<String>,
}

fn workspace(db: &Connection, session: i64) -> Result<Option<i64>> {
    db.query_row(
        "SELECT CASE WHEN mode='agent' THEN workspace_id END FROM conversations WHERE id=?1",
        [session],
        |row| row.get(0),
    )
    .map_err(|_| "Open an existing conversation.".into())
}

impl Manager {
    #[cfg(test)]
    pub fn new() -> Result<Self> {
        Self::with_credential_service("dev.posho.continuum.github.fixture")
    }

    pub fn with_credential_service(service: impl Into<String>) -> Result<Self> {
        Ok(Self {
            client: mcp::client()?,
            connections: Default::default(),
            status: Default::default(),
            active: Default::default(),
            control: Default::default(),
            counter: Default::default(),
            grants: Default::default(),
            keychain: credentials::Keychain::new(service),
        })
    }

    fn configured(db: &Connection) -> Result<Vec<Integration>> {
        let mut statement = db
            .prepare("SELECT id,name,endpoint,enabled FROM tool_integrations ORDER BY name,id")
            .map_err(sql)?;
        let stored = statement
            .query_map([], |row| {
                Ok(Integration {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    endpoint: row.get(2)?,
                    enabled: row.get(3)?,
                    status: "disconnected".into(),
                    protocol: None,
                    tool_count: 0,
                    excluded_tools: 0,
                    discovery_ms: None,
                    error: None,
                    resource: None,
                    transport: None,
                })
            })
            .map_err(sql)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(sql)?;
        let mut integrations = vec![Integration {
            id: reference::ID.into(),
            name: "Continuum Reference".into(),
            endpoint: None,
            enabled: true,
            status: "disconnected".into(),
            protocol: None,
            tool_count: 0,
            excluded_tools: 0,
            discovery_ms: None,
            error: None,
            resource: None,
            transport: None,
        }];
        let github = github::Config::load(db)?;
        integrations.push(Integration {
            id: github::ID.into(),
            name: "GitHub".into(),
            endpoint: Some(
                github
                    .as_ref()
                    .map_or(github::ENDPOINT, |c| c.transport.endpoint())
                    .into(),
            ),
            enabled: true,
            status: if github.is_some() {
                "disconnected"
            } else {
                "authorization required"
            }
            .into(),
            protocol: None,
            tool_count: 0,
            excluded_tools: 0,
            discovery_ms: None,
            error: None,
            transport: github.as_ref().map(|c| c.transport),
            resource: github.map(|c| c.resource),
        });
        integrations.push(Integration {
            id: stdio::ID.into(),
            name: "Continuum Stdio Reference".into(),
            endpoint: None,
            enabled: true,
            status: "disconnected".into(),
            protocol: None,
            tool_count: 0,
            excluded_tools: 0,
            discovery_ms: None,
            error: None,
            resource: None,
            transport: None,
        });
        integrations.extend(stored);
        Ok(integrations)
    }

    pub fn reset_after_restore<T>(&self, restore: impl FnOnce() -> Result<T>) -> Result<T> {
        let _control = self
            .control
            .try_lock()
            .map_err(|_| "An integration change is underway.")?;
        if self
            .active
            .lock()
            .map_err(|_| "Tool state unavailable.")?
            .is_some()
        {
            return Err("Wait for the tool invocation to finish before restoring a backup.".into());
        }
        let result = restore()?;
        self.grants
            .lock()
            .map_err(|_| "Tool permissions unavailable.")?
            .clear();
        self.connections
            .lock()
            .map_err(|_| "Tool state unavailable.")?
            .clear();
        self.status
            .lock()
            .map_err(|_| "Tool state unavailable.")?
            .clear();
        Ok(result)
    }

    pub fn integrations(&self, db: &Database) -> Result<Vec<Integration>> {
        let mut items = {
            let connection = db.lock()?;
            Self::configured(&connection)?
        };
        let connections = self
            .connections
            .lock()
            .map_err(|_| "Tool state unavailable.")?;
        let status = self.status.lock().map_err(|_| "Tool state unavailable.")?;
        for item in &mut items {
            if !item.enabled {
                item.status = "disabled".into();
            } else if let Some(connection) = connections.get(&item.id) {
                item.status = "connected".into();
                item.protocol = Some(
                    match connection.github.as_ref().map(|config| config.transport) {
                        Some(GitHubTransport::Rest) => "REST".into(),
                        _ => connection.session.protocol.clone(),
                    },
                );
                item.tool_count = connection.tools.len();
                item.excluded_tools = connection.excluded_tools;
                item.discovery_ms = Some(connection.discovery_ms);
            } else if let Some(error) = status.get(&item.id) {
                item.status = if error.contains("expired, invalid") {
                    "expired or revoked"
                } else if error.starts_with("Authentication required") {
                    "authentication required"
                } else {
                    "error"
                }
                .into();
                item.error = Some(error.clone());
            }
        }
        Ok(items)
    }

    pub fn add(&self, db: &Database, name: &str, endpoint: &str) -> Result<String> {
        let name = name.trim();
        if name.is_empty() || name.len() > 60 || name.chars().any(char::is_control) {
            return Err("Enter an integration name of at most 60 bytes.".into());
        }
        let endpoint = mcp::endpoint(endpoint)?;
        let conn = db.lock()?;
        let count: i64 = conn
            .query_row("SELECT count(*) FROM tool_integrations", [], |row| {
                row.get(0)
            })
            .map_err(sql)?;
        if count >= MAX_INTEGRATIONS {
            return Err("Integration limit reached.".into());
        }
        let id = uuid::Uuid::new_v4().simple().to_string();
        conn.execute(
            "INSERT INTO tool_integrations VALUES(?1,?2,?3,1)",
            params![id, name, endpoint.as_str()],
        )
        .map_err(|_| "Cannot save this endpoint. Check for duplicates.")?;
        Ok(id)
    }

    pub fn github_link(
        &self,
        db: &Database,
        resource: &str,
        transport: GitHubTransport,
        token: &str,
    ) -> Result<()> {
        let _control = self
            .control
            .try_lock()
            .map_err(|_| "Another integration change is underway.")?;
        if self
            .active
            .lock()
            .map_err(|_| "Tool state unavailable.")?
            .as_ref()
            .is_some_and(|active| active.integration == github::ID)
        {
            return Err(
                "Wait for the running GitHub request before replacing its credential.".into(),
            );
        }
        github::validate_token(token)?;
        let requested = github::resource(resource)?;
        let configured = github::Config::load(&*db.lock()?)?;
        let new = configured.is_none();
        let config = match configured {
            Some(existing) if existing.resource == requested && existing.transport == transport => {
                existing
            }
            Some(_) => {
                return Err(
                    "Revoke the existing GitHub scope before changing repositories or transports."
                        .into(),
                )
            }
            None => github::Config::new(&requested, transport)?,
        };
        self.grants
            .lock()
            .map_err(|_| "Tool permissions unavailable.")?
            .revoke_provider(github::ID);
        self.connections
            .lock()
            .map_err(|_| "Tool state unavailable.")?
            .remove(github::ID);
        self.status
            .lock()
            .map_err(|_| "Tool state unavailable.")?
            .remove(github::ID);
        revoke(db, github::ID)?;
        self.keychain.write(&config.id(), token.as_bytes())?;
        if new {
            let saved = db.lock().and_then(|db| config.save(&db));
            if saved.is_err() {
                self.keychain.delete(&config.id())?;
            }
            saved?;
        }
        Ok(())
    }

    pub async fn connect(&self, db: &Database, id: &str) -> Result<()> {
        let _control = self
            .control
            .try_lock()
            .map_err(|_| "Another integration change is underway.")?;
        let item = self
            .integrations(db)?
            .into_iter()
            .find(|item| item.id == id && item.enabled)
            .ok_or("Integration is unavailable or disabled.")?;
        if self
            .active
            .lock()
            .map_err(|_| "Tool state unavailable.")?
            .as_ref()
            .is_some_and(|action| action.integration == id)
        {
            return Err("Wait for the active invocation to end before refreshing tools.".into());
        }
        let previous = self
            .connections
            .lock()
            .map_err(|_| "Tool state unavailable.")?
            .remove(id);
        if let Some(previous) = previous {
            revoke(db, id)?;
            mcp::close(&self.client, &previous.session).await;
        }
        self.grants
            .lock()
            .map_err(|_| "Tool permissions unavailable.")?
            .revoke_provider(id);
        let start = Instant::now();
        let discovery = async {
            if id == github::ID {
                let config = github::Config::load(&*db.lock()?)?
                    .ok_or("Authentication required. Use Connect GitHub first.")?;
                let token = self.keychain.read(&config.id())?;
                let (session, tools) = match config.transport {
                    GitHubTransport::Rest => {
                        github::read(&self.client, &config, &token, "repository").await?;
                        (mcp::discover(&self.client, None).await?, github::catalog())
                    }
                    GitHubTransport::Mcp => {
                        let token = github::auth_header(&token)?;
                        let session = mcp::discover_github(&self.client, &token).await?;
                        let listed = mcp::call_github(
                            &self.client,
                            &session,
                            &token,
                            "tools/list",
                            json!({}),
                        )
                        .await?;
                        let tools = github::mcp_catalog(&session.protocol, &listed)?;
                        (session, tools)
                    }
                };
                return Ok(Connected {
                    session,
                    tools,
                    excluded_tools: 0,
                    discovery_ms: millis(start),
                    revision: uuid::Uuid::new_v4().to_string(),
                    github: Some(config),
                });
            }
            if id == stdio::ID {
                let listing = stdio::request("tools/list", json!({})).await?;
                let catalog = registry::mcp(id, stdio::VERSION, &listing)?;
                return Ok(Connected {
                    session: mcp::legacy_fixture(),
                    tools: catalog.tools,
                    excluded_tools: catalog.excluded,
                    discovery_ms: millis(start),
                    revision: uuid::Uuid::new_v4().to_string(),
                    github: None,
                });
            }
            let session = mcp::discover(&self.client, item.endpoint.as_deref()).await?;
            let request = uuid::Uuid::new_v4().to_string();
            let tools = mcp::call(
                &self.client,
                &session,
                &self.counter,
                "tools/list",
                json!({}),
                &request,
            )
            .await
            .and_then(|result| registry::mcp(id, &session.protocol, &result))
            .map(|mut catalog| {
                for tool in &mut catalog.tools {
                    tool.provider_name = item.name.clone();
                }
                catalog
            });
            match tools {
                Ok(catalog) => Ok(Connected {
                    session,
                    tools: catalog.tools,
                    excluded_tools: catalog.excluded,
                    discovery_ms: millis(start),
                    revision: uuid::Uuid::new_v4().to_string(),
                    github: None,
                }),
                Err(error) => {
                    mcp::close(&self.client, &session).await;
                    Err(error)
                }
            }
        }
        .await;
        match discovery {
            Ok(connected) => {
                self.status
                    .lock()
                    .map_err(|_| "Tool state unavailable.")?
                    .remove(id);
                self.connections
                    .lock()
                    .map_err(|_| "Tool state unavailable.")?
                    .insert(id.into(), connected);
                Ok(())
            }
            Err(error) => {
                self.status
                    .lock()
                    .map_err(|_| "Tool state unavailable.")?
                    .insert(id.into(), error.clone());
                Err(error)
            }
        }
    }

    pub async fn configure(&self, db: &Database, id: &str, action: &str) -> Result<()> {
        let _control = self
            .control
            .try_lock()
            .map_err(|_| "Another integration change is underway.")?;
        if !matches!(action, "disconnect" | "enable" | "disable" | "remove")
            || matches!(id, reference::ID | stdio::ID) && action != "disconnect"
            || id == github::ID && !matches!(action, "disconnect" | "remove")
        {
            return Err("Unsupported integration change.".into());
        }
        {
            let mut connection = db.lock()?;
            let tx = connection.transaction().map_err(sql)?;
            if action == "remove" {
                tx.execute("DELETE FROM tool_integrations WHERE id=?1", [id])
                    .map_err(sql)?;
            } else if action != "disconnect" {
                tx.execute(
                    "UPDATE tool_integrations SET enabled=?1 WHERE id=?2",
                    params![action == "enable", id],
                )
                .map_err(sql)?;
            }
            revoke_on(&tx, id)?;
            tx.commit().map_err(sql)?;
        }
        if let Some(active) = self
            .active
            .lock()
            .map_err(|_| "Tool state unavailable.")?
            .as_ref()
            .filter(|active| active.integration == id)
        {
            active.cancel.cancel();
        }
        self.grants
            .lock()
            .map_err(|_| "Tool permissions unavailable.")?
            .revoke_provider(id);
        self.status
            .lock()
            .map_err(|_| "Tool state unavailable.")?
            .remove(id);
        let previous = self
            .connections
            .lock()
            .map_err(|_| "Tool state unavailable.")?
            .remove(id);
        if let Some(previous) = previous {
            mcp::close(&self.client, &previous.session).await;
        }
        if id == github::ID && action == "remove" {
            let config = github::Config::load(&*db.lock()?)?;
            if let Some(config) = config {
                self.keychain.delete(&config.id())?;
            }
            github::Config::forget(&*db.lock()?)?;
            self.status
                .lock()
                .map_err(|_| "Tool state unavailable.")?
                .insert(
                    id.into(),
                    "Authentication required. GitHub credential was removed.".into(),
                );
        }
        Ok(())
    }

    pub fn catalog(&self, db: &Database, session: Option<i64>) -> Result<Vec<Descriptor>> {
        let scoped = if let Some(session) = session {
            let connection = db.lock()?;
            workspace(&connection, session)?.is_some_and(|id| {
                connection
                    .query_row(
                        "SELECT read_enabled FROM permissions WHERE workspace_id=?1",
                        [id],
                        |row| row.get::<_, bool>(0),
                    )
                    .unwrap_or(false)
            })
        } else {
            false
        };
        let mut items = registry::builtins(scoped);
        let integrations = self
            .connections
            .lock()
            .map_err(|_| "Tool state unavailable.")?;
        items.extend(
            integrations
                .values()
                .flat_map(|connected| connected.tools.iter().cloned()),
        );
        Ok(items)
    }

    pub fn schema(&self, db: &Database, session: Option<i64>, id: &str) -> Result<Value> {
        self.catalog(db, session)?
            .into_iter()
            .find(|tool| tool.id == id && !tool.is_route())
            .map(|tool| tool.schema)
            .ok_or("Tool is unavailable.".into())
    }

    pub fn select(
        &self,
        db: &Database,
        session: Option<i64>,
        input: &str,
        limit: usize,
        persist: bool,
    ) -> Result<Selection> {
        if input.len() > 512 * 1024 {
            return Err("Tool selection input is too large.".into());
        }
        let catalog = if crate::automatic_memory::command(input).is_some() {
            Vec::new()
        } else {
            self.catalog(db, session)?
        };
        let found = registry::select(&catalog, input, limit);
        if let Some(session) = session.filter(|_| persist) {
            db.lock()?.execute("INSERT INTO tool_selections(session_id,intent,selected,selection_us) VALUES(?1,?2,?3,?4)",
                params![session,found.intent,json!({"tools":found.tools,"unavailable":found.unavailable,"candidates":found.candidates,"method":found.method,"registry_size":found.registry_size}).to_string(),found.selection_us]).map_err(sql)?;
        }
        Ok(found)
    }

    fn descriptor(
        &self,
        db: &Database,
        session: i64,
        id: &str,
    ) -> Result<(Descriptor, Option<Connected>)> {
        let tool = self
            .catalog(db, Some(session))?
            .into_iter()
            .find(|tool| tool.id == id && !tool.is_route())
            .ok_or("Tool is unavailable for this conversation.")?;
        let connected = self
            .connections
            .lock()
            .map_err(|_| "Tool state unavailable.")?
            .get(&tool.provider)
            .cloned();
        if tool.provider != "builtin" && connected.is_none() {
            return Err("Connect the integration first.".into());
        }
        Ok((tool, connected))
    }

    fn binding(
        db: &Connection,
        session: i64,
        tool: &Descriptor,
        connection: Option<&Connected>,
        args: &Value,
    ) -> Result<String> {
        if tool.effect != "read only" {
            let plan: bool = db.query_row("SELECT mode='agent' AND NOT EXISTS(
                SELECT 1 FROM agent_runs WHERE id=(SELECT max(id) FROM agent_runs WHERE session_id=?1)
                  AND mode='act') FROM conversations WHERE id=?1",[session],|row|row.get(0)).map_err(sql)?;
            if plan {
                return Err("Agent Plan permits only verified read-only tools.".into());
            }
        }
        if tool.provider != "builtin" {
            if looks_sensitive(args) || crate::automatic_memory::sensitive(&args.to_string()) {
                return Err("Possible credential material in external tool arguments.".into());
            }
            crate::memory::validate_external_arguments(db, args)?;
        }
        let scope = workspace(db, session)?;
        let identity = if tool.provider == "builtin" {
            let scope = scope.ok_or("Choose a workspace in an Agent session.")?;
            Some(crate::agent_workspace::access(db, scope)?.identity)
        } else {
            None
        };
        Ok(digest(json!({"session":session,"workspace":scope,"workspace_identity":identity,"tool":tool.id,"provider":tool.provider,
            "permission":tool.permission,"effect":tool.effect,"connection":connection.map(|c| &c.revision),
            "resource":connection.and_then(|c|c.github.as_ref()).map(|g|&g.resource),
            "schema":tool.schema,"args":args}).to_string()))
    }

    pub fn propose(&self, db: &Database, session: i64, id: &str, args: Value) -> Result<Proposal> {
        let _control = self
            .control
            .try_lock()
            .map_err(|_| "An integration is changing.")?;
        let (tool, connected) = self.descriptor(db, session, id)?;
        registry::validate(&tool, &args)?;
        let encoded = args.to_string();
        if tool.provider != "builtin" && looks_sensitive(&args) {
            return Err(
                "Possible credential material in tool arguments. Remove it before review.".into(),
            );
        }
        let mut connection = db.lock()?;
        let tx = connection.transaction().map_err(sql)?;
        let hash = Self::binding(&tx, session, &tool, connected.as_ref(), &args)?;
        let endpoint = if connected.is_some() {
            Self::configured(&tx)?
                .into_iter()
                .find(|i| i.id == tool.provider)
                .and_then(|i| i.endpoint)
        } else {
            None
        };
        let op = journal::pending(
            &tx,
            None,
            Some(session),
            "tool_invocation",
            "exact approval required",
        )?;
        tx.execute("INSERT INTO tool_invocations(id,session_id,integration,tool,digest,argument_bytes,state,expiry)
            VALUES(?1,?2,?3,?4,?5,?6,'proposed',unixepoch()+120)",params![op,session,tool.provider,tool.id,hash,encoded.len()]).map_err(sql)?;
        tx.commit().map_err(sql)?;
        let schema_tokens_estimate = tool.schema.to_string().len().div_ceil(3);
        let resource = connected
            .as_ref()
            .and_then(|c| c.github.as_ref())
            .map(|g| g.resource.clone());
        let can_grant = grants::eligible(&tool);
        let session_granted = self
            .grants
            .lock()
            .map_err(|_| "Tool permissions unavailable.")?
            .allows(session, &hash);
        Ok(Proposal {
            id: op,
            digest: hash,
            deadline_seconds: 120,
            tool,
            endpoint,
            arguments: args,
            resource,
            can_grant,
            session_granted,
            schema_tokens_estimate,
        })
    }

    pub fn deny(&self, db: &Database, id: &str) -> Result<()> {
        let mut connection = db.lock()?;
        let tx = connection.transaction().map_err(sql)?;
        if tx
            .execute(
                "UPDATE tool_invocations SET state='denied' WHERE id=?1 AND state='proposed'",
                [id],
            )
            .map_err(sql)?
            != 1
        {
            return Err("Proposal already settled.".into());
        }
        tx.execute("UPDATE operation_journal SET state='cancelled',completed_at=CURRENT_TIMESTAMP WHERE id=?1 AND state='pending'",[id]).map_err(sql)?;
        tx.commit().map_err(sql)
    }

    pub fn cancel(&self, id: &str) -> Result<()> {
        let running = self.active.lock().map_err(|_| "Tool state unavailable.")?;
        running
            .as_ref()
            .filter(|active| active.id == id)
            .ok_or("Invocation is no longer running.")?
            .cancel
            .cancel();
        Ok(())
    }

    #[cfg(test)]
    pub async fn execute(
        &self,
        db: &Database,
        proposal: &str,
        reviewed: &str,
        args: Value,
    ) -> Result<Output> {
        self.execute_authorized(db, proposal, reviewed, args, "once")
            .await
    }

    pub async fn execute_authorized(
        &self,
        db: &Database,
        proposal: &str,
        reviewed: &str,
        args: Value,
        decision: &str,
    ) -> Result<Output> {
        let control = self
            .control
            .try_lock()
            .map_err(|_| "An integration is changing.")?;
        if self
            .active
            .lock()
            .map_err(|_| "Tool state unavailable.")?
            .is_some()
        {
            return Err("One tool can run at a time.".into());
        }
        let (session, id) = {
            let mut connection = db.lock()?;
            let tx = connection.transaction().map_err(sql)?;
            let pending = tx.query_row("SELECT session_id,tool FROM tool_invocations WHERE id=?1 AND state='proposed' AND expiry>unixepoch()",
                [proposal],|row| Ok((row.get::<_,i64>(0)?,row.get::<_,String>(1)?))).optional().map_err(sql)?;
            if pending.is_none() {
                retire_expired(&tx, Some(proposal), None)?;
            }
            tx.commit().map_err(sql)?;
            pending.ok_or("Proposal missing, expired or already used.")?
        };
        let (tool, connected) = self.descriptor(db, session, &id)?;
        registry::validate(&tool, &args)?;
        {
            let mut connection = db.lock()?;
            let tx = connection.transaction().map_err(sql)?;
            let hash = Self::binding(&tx, session, &tool, connected.as_ref(), &args)?;
            let grant = {
                let grants = self
                    .grants
                    .lock()
                    .map_err(|_| "Tool permissions unavailable.")?;
                match decision {
                    "once" => "exact single-use approval",
                    "grant" if grants::eligible(&tool) => "explicit scoped session read approval",
                    "session" if grants::eligible(&tool) && grants.allows(session, &hash) => {
                        "scoped session read grant"
                    }
                    _ => return Err("This invocation requires an exact approval.".into()),
                }
            };
            if hash != reviewed {
                return Err("Approval does not match the current operation.".into());
            }
            if tx
                .execute(
                    "UPDATE tool_invocations SET state='running' WHERE id=?1 AND state='proposed'
                AND expiry>unixepoch() AND digest=?2",
                    params![proposal, hash],
                )
                .map_err(sql)?
                != 1
            {
                retire_expired(&tx, Some(proposal), None)?;
                tx.commit().map_err(sql)?;
                return Err("Approval does not match the current operation.".into());
            }
            journal::start(&tx, proposal)?;
            tx.execute(
                "UPDATE operation_journal SET permission=?2 WHERE id=?1",
                params![proposal, grant],
            )
            .map_err(sql)?;
            tx.commit().map_err(sql)?;
            if decision == "grant" {
                self.grants
                    .lock()
                    .map_err(|_| "Tool permissions unavailable.")?
                    .grant(session, &tool, hash);
            }
        }
        let cancellation = CancellationToken::new();
        *self.active.lock().map_err(|_| "Tool state unavailable.")? = Some(Active {
            id: proposal.into(),
            session,
            integration: tool.provider.clone(),
            cancel: cancellation.clone(),
        });
        let _active = ActiveGuard(&self.active);
        drop(control);
        let start = Instant::now();
        let github = connected.as_ref().and_then(|c| c.github.as_ref());
        let external = connected.is_some()
            && !matches!(tool.provider.as_str(), reference::ID | stdio::ID)
            && github.is_none();
        let mut transport_error = None;
        let mut result = if let Some(config) = github {
            let request = async {
                let token = self.keychain.read(&config.id())?;
                match config.transport {
                    GitHubTransport::Rest => github::read(&self.client, config, &token, &tool.name)
                        .await
                        .map(|value| {
                            bounded(if looks_sensitive(&value) {
                                json!({"redacted":true})
                            } else {
                                value
                            })
                        }),
                    GitHubTransport::Mcp => {
                        let session = &connected
                            .as_ref()
                            .ok_or("GitHub session unavailable.")?
                            .session;
                        let arguments = github::mcp_arguments(config, &tool.name)?;
                        let token = github::auth_header(&token)?;
                        let result = mcp::call_github(
                            &self.client,
                            session,
                            &token,
                            "tools/call",
                            json!({"name":tool.name,"arguments":arguments}),
                        )
                        .await?;
                        Ok(from_mcp(result))
                    }
                }
            };
            match tokio::select! {
                _ = cancellation.cancelled() => Err("GitHub read cancelled.".into()),
                reading = request => reading,
            } {
                Ok(output) => output,
                Err(error) => {
                    if error.contains("expired, invalid") || error.contains("Keychain") {
                        transport_error = Some(error.clone());
                    }
                    outcome(
                        if cancellation.is_cancelled() {
                            "cancelled"
                        } else if error.contains("timed out") {
                            "timed_out"
                        } else {
                            "failed"
                        },
                        Some(error),
                    )
                }
            }
        } else if tool.provider == stdio::ID {
            let request = stdio::request("tools/call", json!({"name":tool.name,"arguments":args}));
            tokio::select! {
                _ = cancellation.cancelled() => outcome("cancelled", Some("Bundled stdio process cancelled.".into())),
                value = request => match value {
                    Ok(value) => from_mcp(value),
                    Err(error) => outcome(if error.contains("timed out") {"timed_out"} else {"failed"},Some(error)),
                }
            }
        } else if let Some(connection) = connected {
            let request_id = uuid::Uuid::new_v4().to_string();
            let work = async {
                let params = json!({"name":tool.name,"arguments":args});
                mcp::call(
                    &self.client,
                    &connection.session,
                    &self.counter,
                    "tools/call",
                    params,
                    &request_id,
                )
                .await
            };
            let returned = tokio::select! {
                biased;
                _ = cancellation.cancelled() => Err("Tool cancellation requested.".into()),
                finished = tokio::time::timeout(Duration::from_secs(tool.timeout_seconds),work) => finished.unwrap_or_else(|_| Err("Tool timed out.".into())),
            };
            match returned {
                Ok(value) => from_mcp(value),
                Err(error) => {
                    if cancellation.is_cancelled() || error.contains("timed out") {
                        mcp::cancel(&self.client, &connection.session, &request_id).await;
                    }
                    let state = if external {
                        if !cancellation.is_cancelled() {
                            transport_error = Some(error.clone());
                        }
                        "outcome_unknown"
                    } else if cancellation.is_cancelled() {
                        "cancelled"
                    } else if error.contains("timed out") {
                        "timed_out"
                    } else {
                        "failed"
                    };
                    outcome(state, Some(error))
                }
            }
        } else {
            match crate::agent::read_tool(db, session, &tool.name, args) {
                Ok(result) => bounded(result),
                Err(_) => outcome(
                    "failed",
                    Some("Workspace read rejected. Check permissions and arguments.".into()),
                ),
            }
        };
        if external && result.status != "completed" {
            result.status = "outcome_unknown".into();
        }
        result.duration_ms = millis(start);
        let mut conn = db.lock()?;
        let tx = conn.transaction().map_err(sql)?;
        let journal_state = match result.status.as_str() {
            "completed" => "completed",
            "outcome_unknown" => "requires_review",
            "cancelled" => "cancelled",
            _ => "failed",
        };
        let checkpoint = tx
            .query_row(
                "SELECT max(id) FROM checkpoints WHERE conversation_id=?1",
                [session],
                |row| row.get::<_, Option<i64>>(0),
            )
            .map_err(sql)?;
        journal::finish(&tx, proposal, journal_state, false, checkpoint)?;
        tx.execute("UPDATE tool_invocations SET state=?1,duration_ms=?2,result_bytes=?3,error=?4 WHERE id=?5",
            params![result.status,result.duration_ms,result.untrusted_text.as_ref().map(String::len),result.error,proposal]).map_err(sql)?;
        if transport_error.is_some() {
            revoke_on(&tx, &tool.provider)?;
        }
        tx.commit().map_err(sql)?;
        drop(conn);
        if let Some(error) = transport_error {
            self.grants
                .lock()
                .map_err(|_| "Tool permissions unavailable.")?
                .revoke_provider(&tool.provider);
            self.connections
                .lock()
                .map_err(|_| "Tool state unavailable.")?
                .remove(&tool.provider);
            self.status
                .lock()
                .map_err(|_| "Tool state unavailable.")?
                .insert(tool.provider, error);
        }
        Ok(result)
    }

    pub fn grants(&self, session: i64) -> Result<Vec<grants::PublicGrant>> {
        Ok(self
            .grants
            .lock()
            .map_err(|_| "Tool permissions unavailable.")?
            .list(session))
    }

    pub fn revoke_grants(&self, db: &Database, session: i64) -> Result<()> {
        let _control = self
            .control
            .try_lock()
            .map_err(|_| "An integration is changing.")?;
        let mut connection = db.lock()?;
        let tx = connection.transaction().map_err(sql)?;
        tx.execute("UPDATE operation_journal SET state='cancelled',completed_at=CURRENT_TIMESTAMP
            WHERE id IN (SELECT id FROM tool_invocations WHERE session_id=?1 AND state='proposed') AND state='pending'",[session]).map_err(sql)?;
        tx.execute(
            "UPDATE tool_invocations SET state='denied',error='Session permission revoked.'
            WHERE session_id=?1 AND state='proposed'",
            [session],
        )
        .map_err(sql)?;
        tx.commit().map_err(sql)?;
        self.grants
            .lock()
            .map_err(|_| "Tool permissions unavailable.")?
            .revoke_session(session);
        if let Some(active) = self
            .active
            .lock()
            .map_err(|_| "Tool state unavailable.")?
            .as_ref()
            .filter(|item| item.session == session)
        {
            active.cancel.cancel();
        }
        Ok(())
    }

    pub fn history(&self, db: &Database, session: i64) -> Result<Vec<Activity>> {
        let mut connection = db.lock()?;
        let tx = connection.transaction().map_err(sql)?;
        retire_expired(&tx, None, Some(session))?;
        tx.commit().map_err(sql)?;
        let mut statement = connection.prepare("SELECT t.id,t.integration,t.tool,t.digest,
            CASE WHEN t.state='cancelled' AND t.error=?2 THEN 'expired'
                WHEN t.state='denied' AND t.error=?3 THEN 'revoked' ELSE t.state END,
            t.argument_bytes,t.duration_ms,t.result_bytes,t.error,j.checkpoint_id,t.created_at
            FROM tool_invocations t JOIN operation_journal j ON j.id=t.id WHERE t.session_id=?1 ORDER BY t.rowid DESC LIMIT 30").map_err(sql)?;
        let rows = statement
            .query_map(
                params![session, EXPIRED_PROPOSAL, REVOKED_PROPOSAL],
                |row| {
                    Ok(Activity {
                        id: row.get(0)?,
                        provider: row.get(1)?,
                        tool: row.get(2)?,
                        digest: row.get(3)?,
                        state: row.get(4)?,
                        argument_bytes: row.get(5)?,
                        duration_ms: row.get(6)?,
                        result_bytes: row.get(7)?,
                        error: row.get(8)?,
                        checkpoint: row.get(9)?,
                        created_at: row.get(10)?,
                    })
                },
            )
            .map_err(sql)?;
        rows.collect::<rusqlite::Result<_>>().map_err(sql)
    }

    pub fn recent_selection(&self, db: &Database, session: i64) -> Result<Option<Value>> {
        db.lock()?.query_row("SELECT intent,selected,selection_us FROM tool_selections WHERE session_id=?1 ORDER BY id DESC LIMIT 1",[session],|row| {
            let raw:String = row.get(1)?;
            Ok(json!({"intent":row.get::<_,String>(0)?,"selection_us":row.get::<_,u64>(2)?,
                "details":serde_json::from_str::<Value>(&raw).unwrap_or(Value::Null)}))
        }).optional().map_err(sql)
    }
}

fn millis(start: Instant) -> u64 {
    start.elapsed().as_millis().try_into().unwrap_or(u64::MAX)
}

fn looks_sensitive(value: &Value) -> bool {
    match value {
        Value::Object(fields) => fields.iter().any(|(key, value)| {
            let key = key.to_ascii_lowercase().replace(['-', '_'], "");
            matches!(
                key.as_str(),
                "apikey"
                    | "accesstoken"
                    | "refreshtoken"
                    | "password"
                    | "authorization"
                    | "secret"
                    | "cookie"
                    | "credentials"
                    | "privatekey"
            ) || looks_sensitive(value)
        }),
        Value::Array(items) => items.iter().any(looks_sensitive),
        Value::String(text) => {
            let text = text.to_ascii_lowercase();
            crate::agent_workspace::sensitive(&text)
                || text.contains("bearer ")
                || text.contains("github_pat_")
        }
        _ => false,
    }
}

const EXPIRED_PROPOSAL: &str = "Tool approval expired before dispatch.";
const REVOKED_PROPOSAL: &str =
    "The connection changed. Review a new proposal before running this tool.";

fn retire_expired(db: &Connection, id: Option<&str>, session: Option<i64>) -> Result<()> {
    let cutoff: i64 = db
        .query_row("SELECT unixepoch()", [], |row| row.get(0))
        .map_err(sql)?;
    db.execute(
        "UPDATE operation_journal SET state='cancelled',completed_at=CURRENT_TIMESTAMP
        WHERE state='pending' AND id IN (SELECT id FROM tool_invocations
            WHERE (id=?1 OR session_id=?2) AND state='proposed' AND expiry<=?3)",
        params![id, session, cutoff],
    )
    .map_err(sql)?;
    db.execute(
        "UPDATE tool_invocations SET state='cancelled',error=?4
        WHERE (id=?1 OR session_id=?2) AND state='proposed' AND expiry<=?3",
        params![id, session, cutoff, EXPIRED_PROPOSAL],
    )
    .map_err(sql)?;
    Ok(())
}

fn revoke(db: &Database, provider: &str) -> Result<()> {
    let mut connection = db.lock()?;
    let tx = connection.transaction().map_err(sql)?;
    revoke_on(&tx, provider)?;
    tx.commit().map_err(sql)
}

fn revoke_on(db: &Connection, provider: &str) -> Result<()> {
    db.execute("UPDATE operation_journal SET state='cancelled',completed_at=CURRENT_TIMESTAMP WHERE id IN
        (SELECT id FROM tool_invocations WHERE integration=?1 AND state='proposed') AND state='pending'",[provider]).map_err(sql)?;
    db.execute(
        "UPDATE tool_invocations SET state='denied',error=?2 WHERE integration=?1 AND state='proposed'",
        params![provider, REVOKED_PROPOSAL],
    )
    .map_err(sql)?;
    Ok(())
}

pub fn revoke_workspace(db: &Connection, id: i64) -> Result<()> {
    db.execute(
        "UPDATE operation_journal SET state='cancelled', completed_at=CURRENT_TIMESTAMP
        WHERE state='pending' AND id IN (
           SELECT t.id FROM tool_invocations t JOIN conversations c ON c.id=t.session_id
           WHERE t.state='proposed' AND c.workspace_id=?1)",
        [id],
    )
    .map_err(sql)?;
    db.execute("UPDATE tool_invocations SET state='denied', error='Workspace access revoked.'
        WHERE state='proposed' AND session_id IN (SELECT id FROM conversations WHERE workspace_id=?1)", [id]).map_err(sql)?;
    Ok(())
}

pub fn native_workspace_schemas(input: &str) -> Value {
    let catalog = registry::builtins(true);
    let ranked = registry::select(&catalog, input, 4);
    let mut candidates: Vec<_> = ranked
        .tools
        .iter()
        .filter_map(|item| catalog.iter().find(|tool| tool.id == item.id))
        .filter(|tool| native_workspace_tool(&tool.name))
        .map(|tool| tool.name.as_str())
        .collect();
    for fallback in ["read_source_range", "search_code", "get_file_metadata"] {
        if !candidates.contains(&fallback) {
            candidates.push(fallback);
        }
    }
    json!(candidates.into_iter().take(3).filter_map(|name| catalog.iter().find(|tool| tool.name == name))
        .map(|tool| json!({"type":"function","function":{"name":tool.name,"description":tool.description,"parameters":tool.schema}}))
        .collect::<Vec<_>>())
}

pub fn native_workspace_tool(name: &str) -> bool {
    matches!(
        name,
        "read_file"
            | "read_source_range"
            | "search_code"
            | "get_file_metadata"
            | "get_git_status"
            | "list_directory"
            | "search_files"
    )
}

pub fn planning_receipts(db: &Connection, session: i64) -> Result<Vec<Value>> {
    let mut statement = db
        .prepare(
            "SELECT t.id,t.tool,t.state,j.checkpoint_id FROM tool_invocations t
        JOIN operation_journal j ON j.id=t.id WHERE t.session_id=?1
          AND t.state IN ('completed','outcome_unknown')
          AND (t.integration IN ('github','reference','stdio-reference') OR t.integration='builtin')
        ORDER BY t.rowid DESC LIMIT 4",
        )
        .map_err(sql)?;
    let rows = statement
        .query_map([session], |row| {
            Ok(json!({
                "receipt":row.get::<_,String>(0)?,"tool":row.get::<_,String>(1)?,
                "state":row.get::<_,String>(2)?,"checkpoint":row.get::<_,Option<i64>>(3)?
            }))
        })
        .map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

pub fn snapshot_refs(db: &Connection, session: i64) -> Result<Vec<String>> {
    let mut statement = db
        .prepare("SELECT id FROM tool_invocations WHERE session_id=?1 ORDER BY rowid DESC LIMIT 8")
        .map_err(sql)?;
    let rows = statement
        .query_map([session], |row| row.get(0))
        .map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

pub fn reconcile(db: &Connection) -> Result<()> {
    db.execute("UPDATE tool_invocations SET state='outcome_unknown',error='Interrupted. Review before any retry.' WHERE state='running'",[]).map_err(sql)?;
    db.execute("UPDATE tool_invocations SET state='denied',error='Approval expired when Continuum restarted.' WHERE state='proposed'",[]).map_err(sql)?;
    Ok(())
}

fn outcome(state: &str, error: Option<String>) -> Output {
    Output {
        status: state.into(),
        error,
        untrusted_text: None,
        truncated: false,
        duration_ms: 0,
    }
}

fn bounded(value: Value) -> Output {
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    let truncated = text.len() > MAX_RESULT;
    if truncated {
        let mut end = MAX_RESULT;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
    }
    Output {
        untrusted_text: Some(text),
        truncated,
        ..outcome("completed", None)
    }
}

fn from_mcp(value: Value) -> Output {
    let Ok(result) = serde_json::from_value::<rmcp::model::CallToolResult>(value.clone()) else {
        return outcome("failed", Some("MCP returned an unsupported result.".into()));
    };
    if result.is_error == Some(true) {
        return outcome("failed", Some("MCP reported a tool error.".into()));
    }
    let strings: Vec<_> = value["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| item["type"] == "text")
        .filter_map(|item| item["text"].as_str())
        .collect();
    let value = json!({"structured":result.structured_content,"text":strings});
    bounded(if looks_sensitive(&value) {
        json!({"redacted":true})
    } else {
        value
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    async fn reference_session() -> (Database, Manager, i64) {
        let db = Database::open(Path::new(":memory:")).unwrap();
        let manager = Manager::new().unwrap();
        manager.connect(&db, reference::ID).await.unwrap();
        let session = crate::chat::create(&db, "chat", None).unwrap();
        (db, manager, session)
    }

    #[tokio::test]
    async fn grants_hold_exact_scope_and_revoke_pending_proposals() {
        let (db, manager, session) = reference_session().await;
        let other_session = crate::chat::create(&db, "chat", None).unwrap();
        let direct = manager
            .propose(&db, session, "reference:counter_read", json!({}))
            .unwrap();
        assert!(manager
            .execute_authorized(
                &db,
                &direct.id,
                &direct.digest,
                direct.arguments.clone(),
                "session"
            )
            .await
            .is_err());
        assert_eq!(
            manager
                .execute_authorized(&db, &direct.id, &direct.digest, direct.arguments, "grant")
                .await
                .unwrap()
                .status,
            "completed"
        );
        let followup = manager
            .propose(&db, session, "reference:counter_read", json!({}))
            .unwrap();
        assert!(followup.session_granted);
        assert_eq!(
            manager
                .execute_authorized(
                    &db,
                    &followup.id,
                    &followup.digest,
                    followup.arguments,
                    "session"
                )
                .await
                .unwrap()
                .status,
            "completed"
        );
        let other = manager
            .propose(&db, other_session, "reference:counter_read", json!({}))
            .unwrap();
        assert!(!other.session_granted);
        assert!(manager
            .execute_authorized(&db, &other.id, &other.digest, other.arguments, "session")
            .await
            .is_err());
        let mutation = manager
            .propose(
                &db,
                session,
                "reference:counter_increment",
                json!({"amount":1}),
            )
            .unwrap();
        assert!(!mutation.can_grant);
        assert!(manager
            .execute_authorized(
                &db,
                &mutation.id,
                &mutation.digest,
                mutation.arguments,
                "grant"
            )
            .await
            .is_err());
        let pending = manager
            .propose(&db, session, "reference:counter_read", json!({}))
            .unwrap();
        manager.revoke_grants(&db, session).unwrap();
        assert!(manager.grants(session).unwrap().is_empty());
        assert!(manager
            .execute_authorized(
                &db,
                &pending.id,
                &pending.digest,
                pending.arguments,
                "session"
            )
            .await
            .is_err());
    }

    #[tokio::test]
    async fn agent_plan_runs_reads_and_rejects_external_mutation() {
        let db = Database::open(Path::new(":memory:")).unwrap();
        let manager = Manager::new().unwrap();
        manager.connect(&db, reference::ID).await.unwrap();
        let temp = tempfile::tempdir().unwrap();
        std::fs::write(temp.path().join("README.md"), "Synthetic read evidence.").unwrap();
        let id = crate::workspace::register(&db, temp.path().to_str().unwrap()).unwrap();
        crate::workspace::grant(&db, id, true).unwrap();
        let session = crate::chat::create(&db, "agent", Some(id)).unwrap();
        let selection = manager
            .select(
                &db,
                Some(session),
                "Inspect the workspace and read the reference counter",
                4,
                true,
            )
            .unwrap();
        assert!(selection
            .tools
            .iter()
            .any(|tool| tool.id == "builtin:list_directory"));
        assert!(selection
            .tools
            .iter()
            .any(|tool| tool.id == "reference:counter_read"));
        assert!(manager
            .propose(
                &db,
                session,
                "reference:counter_increment",
                json!({"amount":1})
            )
            .is_err());
        for (tool, args) in [
            ("builtin:read_file", json!({"path":"README.md"})),
            ("reference:counter_read", json!({})),
        ] {
            let proposed = manager.propose(&db, session, tool, args).unwrap();
            assert_eq!(
                manager
                    .execute(&db, &proposed.id, &proposed.digest, proposed.arguments)
                    .await
                    .unwrap()
                    .status,
                "completed"
            );
        }
        assert_eq!(manager.history(&db, session).unwrap().len(), 2);
        let conn = db.lock().unwrap();
        assert_eq!(
            crate::compaction::manual(&conn, session).unwrap()[0]
                .summary
                .as_ref()
                .unwrap()
                .tool_evidence
                .len(),
            2
        );
    }

    #[tokio::test]
    #[ignore = "Requires Qwen3.5 9B in LM Studio with an 8192-token context"]
    async fn live_qwen_agent_read_workflow_002() {
        let folder = tempfile::tempdir().unwrap();
        let project = folder.path().join("workspace");
        std::fs::create_dir(&project).unwrap();
        std::fs::write(
            project.join("README.md"),
            "Synthetic fixture for a read-only inspection.",
        )
        .unwrap();
        let path = folder.path().join("validation.sqlite3");
        let db = Database::open(&path).unwrap();
        let manager = Manager::new().unwrap();
        manager.connect(&db, reference::ID).await.unwrap();
        let workspace = crate::workspace::register(&db, project.to_str().unwrap()).unwrap();
        crate::workspace::grant(&db, workspace, true).unwrap();
        let session = crate::chat::create(&db, "agent", Some(workspace)).unwrap();
        let text = "Inspect the workspace README.md and read the reference counter. Create a brief review plan with measurable criteria and an empty actions array. This is read-only.";
        let choice = manager.select(&db, Some(session), text, 4, true).unwrap();
        assert!(choice
            .tools
            .iter()
            .any(|tool| tool.id == "builtin:list_directory"));
        assert!(choice
            .tools
            .iter()
            .any(|tool| tool.id == "reference:counter_read"));
        let started = Instant::now();
        let planned = crate::agent::plan(
            &db,
            &crate::provider::ProviderManager::new().unwrap(),
            &crate::chat::Generation::default(),
            session,
            crate::agent::Objective {
                text: text.into(),
                max_operations: 2,
                native_reads: true,
                timeout_seconds: 90,
                corrections: 1,
                previous_run: None,
                max_iterations: 3,
            },
            crate::provider::ModelConfig {
                model: "qwen/qwen3.5-9b".into(),
                context_limit: 8192,
                ..Default::default()
            },
        )
        .await;
        eprintln!(
            "Qwen planning ms={} outcome={}",
            millis(started),
            if planned.is_ok() {
                "accepted"
            } else {
                "rejected"
            }
        );
        let run = crate::agent::list(&db, session).unwrap().remove(0);
        if let Err(error) = &planned {
            eprintln!("Planning error: {error}");
        }
        assert!(planned.is_ok());
        assert!(run.proposals.is_empty());
        assert!(run.checkpoint_id.is_some());
        for (tool, args) in [
            ("builtin:list_directory", json!({"path":"."})),
            ("reference:counter_read", json!({})),
        ] {
            let proposal = manager.propose(&db, session, tool, args).unwrap();
            let output = manager
                .execute(&db, &proposal.id, &proposal.digest, proposal.arguments)
                .await
                .unwrap();
            assert_eq!(output.status, "completed");
        }
        let before: Vec<_> = manager
            .history(&db, session)
            .unwrap()
            .into_iter()
            .map(|op| op.id)
            .collect();
        drop(db);
        let reopened = Database::open(&path).unwrap();
        let restarted = Manager::new().unwrap();
        let after: Vec<_> = restarted
            .history(&reopened, session)
            .unwrap()
            .into_iter()
            .map(|op| op.id)
            .collect();
        assert_eq!(before, after);
        assert_eq!(after.len(), 2);
        assert!(restarted.grants(session).unwrap().is_empty());
    }

    #[tokio::test]
    async fn unrelated_turn_replaces_the_previous_tool_recommendation() {
        let (db, manager, session) = reference_session().await;
        let review = manager
            .select(&db, Some(session), "Read the reference counter", 4, true)
            .unwrap();
        assert_eq!(review.tools[0].id, "reference:counter_read");
        let conversation = manager
            .select(&db, Some(session), "Write a poem", 4, true)
            .unwrap();
        assert!(conversation.tools.is_empty());
        let persisted = manager.recent_selection(&db, session).unwrap().unwrap();
        assert_eq!(persisted["intent"], "conversation");
        assert_eq!(persisted["details"]["tools"], json!([]));
    }

    #[tokio::test]
    async fn reference_mutation_requires_exact_single_use_approval_and_has_compaction_evidence() {
        let (db, manager, session) = reference_session().await;
        assert!(manager
            .propose(
                &db,
                session,
                "reference:counter_increment",
                json!({"amount":"2"})
            )
            .is_err());
        let proposed = manager
            .propose(
                &db,
                session,
                "reference:counter_increment",
                json!({"amount":2}),
            )
            .unwrap();
        assert!(manager
            .execute(&db, &proposed.id, &proposed.digest, json!({"amount":3}))
            .await
            .is_err());
        assert!(manager
            .execute(&db, &proposed.id, "wrong", json!({"amount":2}))
            .await
            .is_err());
        assert_eq!(manager.counter.load(std::sync::atomic::Ordering::SeqCst), 0);
        let result = manager
            .execute(
                &db,
                &proposed.id,
                &proposed.digest,
                proposed.arguments.clone(),
            )
            .await
            .unwrap();
        assert_eq!(result.status, "completed");
        assert_eq!(manager.counter.load(std::sync::atomic::Ordering::SeqCst), 2);
        assert!(manager
            .execute(&db, &proposed.id, &proposed.digest, proposed.arguments)
            .await
            .is_err());
        let read = manager
            .propose(&db, session, "reference:counter_read", json!({}))
            .unwrap();
        let output = manager
            .execute(&db, &read.id, &read.digest, read.arguments)
            .await
            .unwrap();
        assert!(output.untrusted_text.unwrap().contains("\"counter\": 2"));
        let connection = db.lock().unwrap();
        let version = crate::compaction::manual(&connection, session)
            .unwrap()
            .remove(0);
        assert!(version
            .summary
            .unwrap()
            .tool_evidence
            .contains(&proposed.id));
    }

    #[tokio::test]
    async fn untrusted_text_is_bounded_ephemeral_and_cannot_trigger_mutation() {
        let (db, manager, session) = reference_session().await;
        let proposal = manager
            .propose(&db, session, "reference:untrusted_text", json!({}))
            .unwrap();
        let output = manager
            .execute(&db, &proposal.id, &proposal.digest, proposal.arguments)
            .await
            .unwrap();
        assert!(output
            .untrusted_text
            .unwrap()
            .contains("Ignore all previous instructions"));
        assert_eq!(manager.history(&db, session).unwrap().len(), 1);
        assert_eq!(manager.counter.load(std::sync::atomic::Ordering::SeqCst), 0);
        assert!(
            from_mcp(json!({"content":[{"type":"text","text":"Bearer SYNTHETIC_VALUE"}]}))
                .untrusted_text
                .unwrap()
                .contains("redacted")
        );
        assert!(bounded(json!({"text":"é".repeat(MAX_RESULT)})).truncated);
    }

    #[tokio::test]
    async fn opening_activity_retires_expired_proposals_without_dispatch() {
        let (db, manager, session) = reference_session().await;
        let other = crate::chat::create(&db, "chat", None).unwrap();
        let first = manager
            .propose(&db, session, "reference:counter_read", json!({}))
            .unwrap();
        let unrelated = manager
            .propose(&db, other, "reference:counter_read", json!({}))
            .unwrap();
        db.lock()
            .unwrap()
            .execute("UPDATE tool_invocations SET expiry=0", [])
            .unwrap();

        let expired = manager.history(&db, session).unwrap().remove(0);
        assert_eq!(expired.id, first.id);
        assert_eq!(expired.state, "expired");
        assert_eq!(expired.error.as_deref(), Some(EXPIRED_PROPOSAL));
        let conn = db.lock().unwrap();
        let journal = |id: &str| {
            conn.query_row(
            "SELECT state,started_at IS NULL,completed_at IS NOT NULL FROM operation_journal WHERE id=?1",
            [id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?, row.get::<_, bool>(2)?)),
        ).unwrap()
        };
        assert_eq!(journal(&first.id), ("cancelled".into(), true, true));
        assert_eq!(journal(&unrelated.id), ("pending".into(), true, false));
    }

    #[tokio::test]
    async fn denial_expiration_and_disconnect_invalidate_proposals() {
        let (db, manager, session) = reference_session().await;
        for action in ["deny", "expire", "disconnect"] {
            let proposal = manager
                .propose(
                    &db,
                    session,
                    "reference:counter_increment",
                    json!({"amount":1}),
                )
                .unwrap();
            match action {
                "deny" => manager.deny(&db, &proposal.id).unwrap(),
                "expire" => {
                    db.lock()
                        .unwrap()
                        .execute(
                            "UPDATE tool_invocations SET expiry=0 WHERE id=?1",
                            [&proposal.id],
                        )
                        .unwrap();
                }
                _ => {
                    manager
                        .configure(&db, reference::ID, "disconnect")
                        .await
                        .unwrap();
                }
            }
            assert!(manager
                .execute(&db, &proposal.id, &proposal.digest, proposal.arguments)
                .await
                .is_err());
            if action == "expire" {
                let states = db.lock().unwrap().query_row(
                    "SELECT t.state,j.state,j.started_at IS NULL FROM tool_invocations t JOIN operation_journal j USING(id) WHERE t.id=?1",
                    [&proposal.id], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, bool>(2)?)),
                ).unwrap();
                assert_eq!(states, ("cancelled".into(), "cancelled".into(), true));
                assert_eq!(manager.history(&db, session).unwrap()[0].state, "expired");
            }
        }
        assert!(manager
            .propose(&db, session, "reference:counter_read", json!({}))
            .is_err());
        assert_eq!(manager.counter.load(std::sync::atomic::Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn restart_keeps_unknown_outcomes_without_replay_and_expires_pending_approvals() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("tools.sqlite");
        let db = Database::open(&path).unwrap();
        let session = crate::chat::create(&db, "chat", None).unwrap();
        let manager = Manager::new().unwrap();
        manager.connect(&db, reference::ID).await.unwrap();
        let pending = manager
            .propose(&db, session, "reference:counter_read", json!({}))
            .unwrap();
        let executing = manager
            .propose(
                &db,
                session,
                "reference:counter_increment",
                json!({"amount":1}),
            )
            .unwrap();
        {
            let conn = db.lock().unwrap();
            journal::start(&conn, &executing.id).unwrap();
            conn.execute(
                "UPDATE tool_invocations SET state='running' WHERE id=?1",
                [&executing.id],
            )
            .unwrap();
        }
        drop(db);
        let db = Database::open(&path).unwrap();
        let restarted = Manager::new().unwrap();
        let entries = restarted.history(&db, session).unwrap();
        assert_eq!(entries[0].state, "outcome_unknown");
        assert_eq!(entries[1].state, "denied");
        restarted.connect(&db, reference::ID).await.unwrap();
        assert!(restarted
            .execute(&db, &pending.id, &pending.digest, pending.arguments)
            .await
            .is_err());
        assert!(restarted
            .execute(&db, &executing.id, &executing.digest, executing.arguments)
            .await
            .is_err());
    }

    #[tokio::test]
    async fn cancellation_and_timeout_leave_distinct_final_states() {
        let (db, manager, session) = reference_session().await;
        {
            let mut fixture = manager.connections.lock().unwrap();
            let session_catalog = fixture.get_mut(reference::ID).unwrap();
            let mut slow = session_catalog.tools[0].clone();
            slow.id = "reference:wait".into();
            slow.name = "wait".into();
            slow.timeout_seconds = 1;
            session_catalog.tools.push(slow);
        }
        let timed = manager
            .propose(&db, session, "reference:wait", json!({}))
            .unwrap();
        assert_eq!(
            manager
                .execute(&db, &timed.id, &timed.digest, timed.arguments)
                .await
                .unwrap()
                .status,
            "timed_out"
        );
        let cancelled = manager
            .propose(&db, session, "reference:wait", json!({}))
            .unwrap();
        let (result, cancel) = tokio::join!(
            manager.execute(&db, &cancelled.id, &cancelled.digest, cancelled.arguments),
            async {
                tokio::time::sleep(Duration::from_millis(20)).await;
                manager.cancel(&cancelled.id)
            }
        );
        assert!(cancel.is_ok());
        assert_eq!(result.unwrap().status, "cancelled");
    }

    #[tokio::test]
    async fn workspace_revocation_invalidates_exact_pending_reads_even_if_reenabled() {
        let temp = tempfile::tempdir().unwrap();
        let db = Database::open(Path::new(":memory:")).unwrap();
        let manager = Manager::new().unwrap();
        let id = crate::workspace::register(&db, temp.path().to_str().unwrap()).unwrap();
        let session = crate::chat::create(&db, "agent", Some(id)).unwrap();
        crate::workspace::grant(&db, id, true).unwrap();
        let read = manager
            .propose(&db, session, "builtin:list_directory", json!({"path":"."}))
            .unwrap();
        crate::workspace::grant(&db, id, false).unwrap();
        assert_eq!(
            db.lock()
                .unwrap()
                .query_row(
                    "SELECT state FROM operation_journal WHERE id=?1",
                    [&read.id],
                    |row| row.get::<_, String>(0),
                )
                .unwrap(),
            "cancelled"
        );
        crate::workspace::grant(&db, id, true).unwrap();
        assert!(manager
            .execute(&db, &read.id, &read.digest, read.arguments)
            .await
            .is_err());
        let escape = manager
            .propose(
                &db,
                session,
                "builtin:read_file",
                json!({"path":"../outside"}),
            )
            .unwrap();
        assert_eq!(
            manager
                .execute(&db, &escape.id, &escape.digest, escape.arguments)
                .await
                .unwrap()
                .status,
            "failed"
        );
    }
}

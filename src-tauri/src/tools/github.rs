use super::registry::Descriptor;
use crate::db::{sql, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const ID: &str = "github";
pub const ENDPOINT: &str = "https://api.github.com";
pub const MCP_ENDPOINT: &str = "https://api.githubcopilot.com/mcp/x/repos/readonly";

#[derive(Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Transport {
    #[default]
    Rest,
    Mcp,
}

impl Transport {
    pub fn endpoint(self) -> &'static str {
        match self {
            Self::Rest => ENDPOINT,
            Self::Mcp => MCP_ENDPOINT,
        }
    }
}

const KEY: &str = "github_read_configuration";
pub const TOOLS: [(&str, &str, &str); 3] = [
    (
        "repository",
        "",
        "Read metadata about the authorized repository.",
    ),
    (
        "list_branches",
        "branches",
        "List branches in the authorized repository.",
    ),
    (
        "list_commits",
        "commits",
        "List recent commits on the default branch.",
    ),
];

#[derive(Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct Config {
    pub resource: String,
    #[serde(default)]
    pub transport: Transport,
    credential: String,
}

pub fn resource(input: &str) -> Result<String> {
    let (owner, repo) = input
        .trim()
        .split_once('/')
        .ok_or("Enter owner/repository.")?;
    let valid = |s: &str| {
        !s.is_empty()
            && s.len() <= 100
            && s != "."
            && s != ".."
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    };
    if !valid(owner) || !valid(repo) {
        return Err("Enter one GitHub repository as owner/repository.".into());
    }
    Ok(format!("{owner}/{repo}").to_ascii_lowercase())
}

impl Config {
    pub fn new(resource: &str, transport: Transport) -> Result<Self> {
        Ok(Self {
            resource: self::resource(resource)?,
            transport,
            credential: uuid::Uuid::new_v4().simple().to_string(),
        })
    }

    pub fn id(&self) -> String {
        crate::integrity::digest(format!(
            "{}|{}|{}",
            self.transport.endpoint(),
            self.resource,
            self.credential
        ))
    }

    pub fn load(db: &Connection) -> Result<Option<Self>> {
        let stored: Option<String> = db
            .query_row("SELECT value FROM settings WHERE key=?1", [KEY], |row| {
                row.get(0)
            })
            .optional()
            .map_err(sql)?;
        stored
            .map(|value| {
                let config: Self = serde_json::from_str(&value)
                    .map_err(|_| "Invalid GitHub connection configuration.")?;
                if resource(&config.resource)? != config.resource
                    || uuid::Uuid::parse_str(&config.credential).is_err()
                {
                    return Err("Invalid GitHub connection configuration.".into());
                }
                Ok(config)
            })
            .transpose()
    }

    pub fn save(&self, db: &Connection) -> Result<()> {
        db.execute("INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![KEY,serde_json::to_string(self).map_err(|_| "Could not encode GitHub configuration.")?]).map_err(sql)?;
        Ok(())
    }

    pub fn forget(db: &Connection) -> Result<()> {
        db.execute("DELETE FROM settings WHERE key=?1", [KEY])
            .map_err(sql)?;
        Ok(())
    }
}

pub fn validate_token(token: &str) -> Result<()> {
    if token.len() < 30
        || token.len() > 256
        || !token.starts_with("github_pat_")
        || !token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err("Enter a fine-grained GitHub personal access token.".into());
    }
    Ok(())
}

pub fn catalog() -> Vec<Descriptor> {
    TOOLS
        .into_iter()
        .map(|(name, _, description)| Descriptor {
            id: format!("{ID}:{name}"),
            provider: ID.into(),
            provider_name: "GitHub".into(),
            name: name.into(),
            label: name.replace('_', " "),
            description: description.into(),
            version: "2026-03-10".into(),
            effect: "read only",
            capability: "GitHub repository",
            permission: "repository-bound read",
            timeout_seconds: 12,
            cancellable: true,
            schema: json!({"type":"object","additionalProperties":false}),
            result: "Bounded untrusted JSON",
        })
        .collect()
}

pub fn mcp_catalog(protocol: &str, listed: &Value) -> Result<Vec<Descriptor>> {
    let names = listed["tools"]
        .as_array()
        .filter(|entries| entries.len() <= 64)
        .ok_or("GitHub MCP did not return a bounded tool catalog.")?;
    if listed
        .get("nextCursor")
        .is_some_and(|value| !value.is_null())
    {
        return Err(
            "GitHub MCP returned a paginated catalog. Use GitHub REST for this profile.".into(),
        );
    }
    let tools: Vec<_> = catalog()
        .into_iter()
        .filter(|tool| {
            tool.name != "repository" && names.iter().any(|entry| entry["name"] == tool.name)
        })
        .map(|mut tool| {
            tool.version = protocol.to_owned();
            tool
        })
        .collect();
    if tools.is_empty() {
        return Err("GitHub MCP did not expose supported repository reads.".into());
    }
    Ok(tools)
}

pub fn mcp_arguments(config: &Config, name: &str) -> Result<Value> {
    if config.transport != Transport::Mcp || !matches!(name, "list_branches" | "list_commits") {
        return Err("Unsupported GitHub MCP read.".into());
    }
    let (owner, repo) = config
        .resource
        .split_once('/')
        .ok_or("GitHub resource unavailable.")?;
    Ok(if name == "list_commits" {
        json!({"owner":owner,"repo":repo,"perPage":12,"fields":["sha","commit"]})
    } else {
        json!({"owner":owner,"repo":repo,"perPage":12})
    })
}

pub fn auth_header(token: &[u8]) -> Result<reqwest::header::HeaderValue> {
    use reqwest::header::HeaderValue;
    let prefixed = zeroize::Zeroizing::new([b"Bearer ".as_slice(), token].concat());
    let mut authorization =
        HeaderValue::from_bytes(&prefixed).map_err(|_| "Invalid GitHub credential format.")?;
    authorization.set_sensitive(true);
    Ok(authorization)
}

fn url(config: &Config, name: &str) -> Result<url::Url> {
    if !matches!(config.transport, Transport::Rest) {
        return Err("GitHub credential is not scoped to REST.".into());
    }
    let suffix = TOOLS
        .iter()
        .find(|tool| tool.0 == name)
        .ok_or("Unsupported GitHub read.")?
        .1;
    let path = resource(&config.resource)?;
    let url = if suffix.is_empty() {
        format!("{ENDPOINT}/repos/{path}")
    } else {
        format!("{ENDPOINT}/repos/{path}/{suffix}?per_page=12")
    };
    url::Url::parse(&url).map_err(|_| "Could not construct GitHub repository URL.".into())
}

pub async fn read(
    client: &reqwest::Client,
    config: &Config,
    token: &[u8],
    name: &str,
) -> Result<Value> {
    use reqwest::header::AUTHORIZATION;
    let authorization = auth_header(token)?;
    let mut response = client
        .get(url(config, name)?)
        .header(AUTHORIZATION, authorization)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2026-03-10")
        .header("User-Agent", "Continuum/0.5.1")
        .send()
        .await
        .map_err(|error| {
            if error.is_timeout() {
                "GitHub read timed out."
            } else {
                "GitHub connection failed."
            }
        })?;
    match response.status().as_u16() {
        200 => (),
        401 => return Err("GitHub credential expired, invalid or revoked.".into()),
        403 | 404 => return Err("GitHub denied repository access or is limiting requests. Check the repository and permissions.".into()),
        _ => return Err("GitHub read failed. Redirects and automatic retries are disabled.".into()),
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "GitHub result was interrupted.")?
    {
        if bytes.len() + chunk.len() > 192 * 1024 {
            return Err("GitHub response exceeded the size limit.".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    let data: Value = serde_json::from_slice(&bytes).map_err(|_| "Invalid GitHub response.")?;
    projection(config, name, &data)
}

fn clipped(value: &Value, limit: usize) -> Option<String> {
    value
        .as_str()
        .map(|text| text.chars().take(limit).collect())
}

fn projection(config: &Config, name: &str, data: &Value) -> Result<Value> {
    if name == "repository" {
        let full = data["full_name"]
            .as_str()
            .filter(|name| name.eq_ignore_ascii_case(&config.resource))
            .ok_or("GitHub returned a different repository than the one authorized.")?;
        return Ok(
            json!({"repository":full,"private":data["private"],"default_branch":clipped(&data["default_branch"],120)}),
        );
    }
    let items = data
        .as_array()
        .ok_or("GitHub returned an unexpected list.")?;
    let records:Vec<_> = items.iter().take(12).map(|item| if name == "list_branches" {
        json!({"name":clipped(&item["name"],120),"sha":clipped(&item["commit"]["sha"],48)})
    } else {
        json!({"sha":clipped(&item["sha"],48),"subject":item["commit"]["message"].as_str().and_then(|s|s.lines().next()).map(|s|s.chars().take(120).collect::<String>()),
            "date":clipped(&item["commit"]["committer"]["date"],40)})
    }).collect();
    Ok(
        json!({"repository":config.resource,"source":"GitHub REST","entries":records,"page":1,"limit":12}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credential_audience_and_arguments_are_fixed_by_configuration() {
        let mut rest = Config::new("Example/Repo", Transport::Rest).unwrap();
        let original = rest.id();
        rest.transport = Transport::Mcp;
        assert_ne!(rest.id(), original);
        assert!(url(&rest, "list_commits").is_err());
        assert!(mcp_arguments(&rest, "delete_repository").is_err());
        assert_eq!(
            mcp_arguments(&rest, "list_branches").unwrap()["repo"],
            "repo"
        );
        assert!(auth_header(b"synthetic-fixture").unwrap().is_sensitive());
        rest.resource = "example/other".into();
        assert_ne!(rest.id(), original);
    }

    #[test]
    fn restricts_urls_to_scoped_https_reads_and_excludes_sensitive_response_fields() {
        for bad in [
            "a/..",
            "a/b?x=1",
            "a/b/foo",
            "https://example.com",
            "a/b#r",
            "a/b%2Fc",
        ] {
            assert!(resource(bad).is_err());
        }
        let config = Config::new("Example/Repo", Transport::Rest).unwrap();
        assert_eq!(
            url(&config, "list_branches").unwrap().as_str(),
            "https://api.github.com/repos/example/repo/branches?per_page=12"
        );
        assert!(url(&config, "create_issue").is_err());
        assert!(projection(&config, "repository", &json!({"full_name":"another/repo"})).is_err());
        let summary=projection(&config,"list_commits",&json!([{"sha":"abcd","commit":{"message":"Subject\nPrivate body","committer":{"email":"synthetic@example.com","date":"2026-11-27"}}}])).unwrap();
        assert_eq!(summary["entries"][0]["subject"], "Subject");
        assert!(!summary.to_string().contains("synthetic@example.com"));
    }
}

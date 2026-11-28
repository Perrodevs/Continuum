use crate::db::Result;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Clone, Serialize)]
pub struct Descriptor {
    pub id: String,
    pub provider: String,
    pub provider_name: String,
    pub name: String,
    pub label: String,
    pub description: String,
    pub version: String,
    pub effect: &'static str,
    pub capability: &'static str,
    pub permission: &'static str,
    pub timeout_seconds: u64,
    pub cancellable: bool,
    pub schema: Value,
    pub result: &'static str,
}

impl Descriptor {
    pub fn is_route(&self) -> bool {
        self.capability == "existing workflow"
    }
}

pub fn builtins(workspace: bool) -> Vec<Descriptor> {
    if !workspace {
        return Vec::new();
    }
    let version = env!("CARGO_PKG_VERSION");
    let mut items: Vec<_> = crate::agent::registry()["read_tools"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let name = entry["name"].as_str()?;
            let capability = if name == "retrieve_project_memory" {
                "project memory"
            } else {
                "workspace"
            };
            Some(Descriptor {
                id: format!("builtin:{name}"),
                provider: "builtin".into(),
                provider_name: "Continuum".into(),
                name: name.into(),
                label: name.replace('_', " "),
                description: entry["description"].as_str()?.into(),
                version: version.into(),
                effect: "read only",
                capability,
                permission: "workspace read and exact review",
                timeout_seconds: 0,
                cancellable: false,
                schema: entry["input_schema"].clone(),
                result: "Scoped JSON",
            })
        })
        .collect();
    items.extend(
        [
            (
                "verification",
                "Review required checks and isolated evidence.",
            ),
            (
                "sandbox",
                "Prepare an individually approved offline command.",
            ),
        ]
        .map(|(name, description)| Descriptor {
            id: format!("builtin:{name}"),
            provider: "builtin".into(),
            provider_name: "Continuum".into(),
            name: name.into(),
            label: name.into(),
            description: description.into(),
            version: version.into(),
            effect: "separate approval",
            capability: "existing workflow",
            permission: "existing Agent approval",
            timeout_seconds: 0,
            cancellable: false,
            schema: Value::Null,
            result: "Agent workflow",
        }),
    );
    items
}

fn schema_is_local(value: &Value) -> bool {
    match value {
        Value::Object(fields) => fields.iter().all(|(name, child)| match name.as_str() {
            "$ref" | "$dynamicRef" | "$recursiveRef" => child
                .as_str()
                .is_some_and(|r| r.starts_with('#') && r.len() <= 256),
            "x-mcp-header" | "pattern" | "patternProperties" => false,
            _ => schema_is_local(child),
        }),
        Value::Array(items) => items.iter().all(schema_is_local),
        _ => true,
    }
}

pub struct DiscoveredTools {
    pub tools: Vec<Descriptor>,
    pub excluded: usize,
}

pub fn mcp(integration: &str, version: &str, tools: &Value) -> Result<DiscoveredTools> {
    let list = tools["tools"].as_array().ok_or("Invalid MCP tool list.")?;
    if list.len() > 64
        || tools
            .get("nextCursor")
            .is_some_and(|cursor| !cursor.is_null())
    {
        return Err(
            "The server returned a tool catalog outside this client's supported limits.".into(),
        );
    }
    let mut known = BTreeSet::new();
    let mut descriptors = vec![];
    for entry in list {
        let Ok(tool) = serde_json::from_value::<rmcp::model::Tool>(entry.clone()) else {
            continue;
        };
        let name = tool.name.as_ref();
        if name.is_empty()
            || name.len() > 72
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
            || !known.insert(name.to_string())
        {
            return Err("MCP tool names are invalid or duplicated.".into());
        }
        let schema = entry["inputSchema"].clone();
        if schema["type"] != "object"
            || schema.to_string().len() > 8192
            || !schema_is_local(&schema)
            || jsonschema::validator_for(&schema).is_err()
        {
            continue;
        }
        let reference = matches!(integration, super::reference::ID | super::stdio::ID);
        let read = reference && name != "counter_increment";
        descriptors.push(Descriptor {
            id: format!("{integration}:{name}"),
            provider: integration.into(),
            provider_name: integration.into(),
            name: name.into(),
            label: name.to_string(),
            description: if reference {
                tool.description
                    .as_deref()
                    .unwrap_or("")
                    .chars()
                    .take(160)
                    .collect()
            } else {
                "Tool reported by the local MCP endpoint. Review the schema and possible effects."
                    .into()
            },
            version: version.into(),
            effect: if read {
                "read only"
            } else if reference {
                "temporary mutation"
            } else {
                "external effects unknown"
            },
            capability: if reference {
                "reference fixture"
            } else {
                "local network"
            },
            permission: "individual approval",
            timeout_seconds: 12,
            cancellable: true,
            schema,
            result: "Bounded untrusted JSON",
        });
    }
    Ok(DiscoveredTools {
        excluded: list.len() - descriptors.len(),
        tools: descriptors,
    })
}

pub fn validate(tool: &Descriptor, args: &Value) -> Result<()> {
    if !args.is_object() || args.to_string().len() > 4096 {
        return Err("Arguments must be a JSON object of at most 4 KiB.".into());
    }
    let validator =
        jsonschema::validator_for(&tool.schema).map_err(|_| "Unsupported tool schema.")?;
    if !validator.is_valid(args) {
        return Err("Arguments do not match this tool's input schema.".into());
    }
    Ok(())
}

#[derive(Serialize, Clone)]
pub struct Choice {
    pub id: String,
    pub label: String,
    pub reason: &'static str,
}

#[derive(Serialize)]
pub struct Selection {
    pub intent: &'static str,
    pub tools: Vec<Choice>,
    pub candidates: Vec<Choice>,
    pub method: &'static str,
    pub unavailable: Vec<&'static str>,
    pub registry_size: usize,
    pub selection_us: u64,
    pub schema_tokens_estimate: usize,
}

pub fn select(catalog: &[Descriptor], input: &str, limit: usize) -> Selection {
    let started = std::time::Instant::now();
    if crate::automatic_memory::command(input).is_some() {
        return Selection {
            intent: "personal_memory",
            tools: Vec::new(),
            candidates: Vec::new(),
            method: "explicit local memory",
            unavailable: Vec::new(),
            registry_size: catalog.len(),
            selection_us: started.elapsed().as_micros().try_into().unwrap_or(u64::MAX),
            schema_tokens_estimate: 0,
        };
    }
    let words: BTreeSet<_> = input
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect();
    let has = |terms: &[&str]| terms.iter().any(|word| words.contains(*word));
    let inspect = has(&[
        "inspect",
        "review",
        "search",
        "list",
        "read",
        "show",
        "find",
        "revisa",
        "busca",
        "inspecciona",
        "muestra",
        "lista",
    ]);
    let workspace = has(&[
        "workspace",
        "repository",
        "repo",
        "code",
        "source",
        "directory",
        "files",
        "archivos",
        "código",
        "proyecto",
        "project",
    ]);
    let memory = workspace
        && !words.contains("github")
        && has(&[
            "recall", "retrieve", "memory", "memories", "memoria", "recupera",
        ])
        && has(&[
            "recall", "retrieve", "show", "find", "recupera", "muestra", "consulta",
        ]);
    let verify = has(&["verify", "tests", "verification", "pruebas", "verifica"]);
    let mut tools = Vec::new();
    let exact: BTreeSet<_> = input
        .split_whitespace()
        .filter_map(|word| word.strip_prefix('@'))
        .collect();
    for tool in catalog {
        if exact.contains(tool.id.as_str()) {
            tools.push(Choice {
                id: tool.id.clone(),
                label: tool.label.clone(),
                reason: "Explicit mention",
            });
        }
    }
    let mut unavailable = Vec::new();
    let github = has(&["github"]);
    let write_request = has(&["push", "delete", "merge", "modify", "elimina", "modifica"]);
    let available_github = catalog
        .iter()
        .any(|tool| tool.provider == super::github::ID);
    for name in ["github", "figma", "browser", "documents"] {
        if words.contains(name)
            && (inspect || exact.contains(name))
            && (name != "github" || !available_github)
        {
            unavailable.push(name);
        }
    }
    let mut add = |id: &str, reason| {
        if let Some(tool) = catalog.iter().find(|tool| tool.id == id) {
            if !tools.iter().any(|item| item.id == id) {
                tools.push(Choice {
                    id: tool.id.clone(),
                    label: tool.label.clone(),
                    reason,
                });
            }
        }
    };
    if github && available_github && !write_request && (inspect || exact.contains("github")) {
        if has(&["branch", "branches", "ramas"]) {
            add("github:list_branches", "GitHub branch inspection");
        }
        if has(&["commit", "commits", "recent", "activity", "actividad"]) {
            add("github:list_commits", "GitHub recent development activity");
        }
        if has(&["repository", "repo", "repositorio", "metadata"]) {
            add("github:repository", "Authorized GitHub repository metadata");
        }
    }
    if github && write_request {
        unavailable.push("GitHub write access");
    }
    if inspect && workspace && !github {
        if has(&["git", "repo", "repository", "github"]) {
            add("builtin:get_git_status", "Repository inspection");
        }
        if has(&["search", "find", "busca"]) {
            add("builtin:search_code", "Source search");
        }
        add("builtin:list_directory", "Workspace inspection");
    }
    if memory {
        add(
            "builtin:retrieve_project_memory",
            "Project memory retrieval",
        );
    }
    if inspect && has(&["counter", "contador"]) {
        add(
            "reference:counter_read",
            "Read the connected reference counter",
        );
    }
    if verify && (workspace || inspect) {
        add("builtin:verification", "Verification requested");
    }
    if (inspect && workspace && !github || memory)
        && !catalog.iter().any(|tool| tool.provider == "builtin")
    {
        unavailable.push("approved workspace");
    }
    let mut candidates = Vec::new();
    if inspect && tools.is_empty() && unavailable.is_empty() {
        let mut scored = catalog
            .iter()
            .filter(|tool| tool.capability == "local network")
            .filter_map(|tool| {
                let common = tool
                    .name
                    .split(|c: char| !c.is_alphanumeric())
                    .filter(|word| {
                        word.len() >= 3
                            && !matches!(*word, "read" | "list" | "show" | "get" | "search")
                    })
                    .filter(|word| words.contains(&word.to_ascii_lowercase()))
                    .count();
                (common > 0).then_some((common, tool))
            })
            .collect::<Vec<_>>();
        scored.sort_by(|(a_score, a), (b_score, b)| b_score.cmp(a_score).then(a.id.cmp(&b.id)));
        let tied = scored
            .first()
            .zip(scored.get(1))
            .is_some_and(|(a, b)| a.0 == b.0);
        candidates = scored
            .iter()
            .take(limit.clamp(1, 6))
            .map(|(_, tool)| Choice {
                id: tool.id.clone(),
                label: tool.label.clone(),
                reason: "Tool name matches the request",
            })
            .collect();
        if !tied {
            tools.extend(candidates.first().cloned());
        }
    }
    tools.truncate(limit.clamp(1, 6));
    let ambiguous = !candidates.is_empty() && tools.is_empty();
    Selection {
        method: if ambiguous {
            "clarification required"
        } else {
            "deterministic"
        },
        candidates,
        intent: if !exact.is_empty() {
            "explicit selection"
        } else if inspect && has(&["counter", "contador"]) {
            "reference inspection"
        } else if github {
            "GitHub repository"
        } else if ambiguous {
            "ambiguous catalog match"
        } else if inspect && workspace {
            "workspace inspection"
        } else if memory {
            "project memory"
        } else if verify && (workspace || inspect) {
            "verification"
        } else {
            "conversation"
        },
        tools,
        unavailable,
        registry_size: catalog.len(),
        selection_us: started.elapsed().as_micros().try_into().unwrap_or(u64::MAX),
        schema_tokens_estimate: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ranking_covers_conversation_workspace_memory_multi_and_mentions() {
        let catalog = builtins(true);
        assert!(select(&catalog, "Write a short poem", 4).tools.is_empty());
        assert_eq!(
            select(&catalog, "Inspect my workspace", 4).tools[0].id,
            "builtin:list_directory"
        );
        assert_eq!(
            select(&catalog, "Recall project memory", 4).tools[0].id,
            "builtin:retrieve_project_memory"
        );
        assert_eq!(
            select(&catalog, "Inspect the repo and retrieve memory", 4)
                .tools
                .len(),
            3
        );
        assert_eq!(
            select(&catalog, "@builtin:read_file inspect workspace", 1).tools[0].reason,
            "Explicit mention"
        );
        assert_eq!(
            select(&catalog, "Inspect my GitHub repository", 3).unavailable,
            ["github"]
        );
        assert_eq!(
            select(&[], "Inspect my workspace", 3).unavailable,
            ["approved workspace"]
        );
    }

    #[test]
    fn selects_only_connected_github_reads_by_intent() {
        let mut catalog = builtins(true);
        catalog.extend(super::super::github::catalog());
        let found=select(&catalog,"Inspect my Continuum repository on GitHub and summarize its current branches and recent development activity.",4);
        assert_eq!(
            found
                .tools
                .iter()
                .map(|tool| tool.id.as_str())
                .collect::<Vec<_>>(),
            [
                "github:list_branches",
                "github:list_commits",
                "github:repository"
            ]
        );
        assert!(select(&catalog, "Push changes to GitHub", 4)
            .tools
            .is_empty());
        let mention = select(&catalog, "@github:list_branches show its branches", 4);
        assert_eq!(mention.tools[0].reason, "Explicit mention");
    }

    #[test]
    fn bounded_catalog_ranking_prefers_clarification_for_ties() {
        for size in [10usize, 50, 100, 500] {
            let mut catalog = Vec::new();
            for index in 0..size {
                let mut descriptor = super::super::github::catalog().remove(0);
                let name = match index {
                    0 => "read_weather_forecast".into(),
                    1 => "read_weather_alerts".into(),
                    _ => format!("read_catalog_{index}"),
                };
                descriptor.id = format!("test:{name}");
                descriptor.name = name;
                descriptor.capability = "local network";
                descriptor.provider = "test".into();
                catalog.push(descriptor);
            }
            let start = std::time::Instant::now();
            let mut samples = Vec::with_capacity(60);
            for _ in 0..30 {
                let tied = select(&catalog, "Read weather", 4);
                assert_eq!(tied.method, "clarification required");
                assert_eq!(tied.candidates.len(), 2);
                assert!(tied.tools.is_empty());
                samples.push(tied.selection_us);
                let precise = select(&catalog, "Read the weather forecast", 4);
                assert_eq!(precise.tools[0].id, "test:read_weather_forecast");
                assert!(precise.schema_tokens_estimate == 0);
                samples.push(precise.selection_us);
            }
            samples.sort_unstable();
            eprintln!(
                "catalog={size} samples=60 p50={}us p95={}us elapsed={:?}",
                samples[30],
                samples[56],
                start.elapsed()
            );
        }
    }

    #[test]
    fn refuses_remote_schema_references_and_nonconforming_arguments() {
        let tools = super::super::reference::listing();
        let mut unsafe_tools = tools.clone();
        unsafe_tools["tools"][0]["inputSchema"]["$ref"] = json!("file:///private/example");
        let rejected = mcp("endpoint", "2026-07-28", &unsafe_tools).unwrap();
        assert_eq!((rejected.tools.len(), rejected.excluded), (2, 1));
        let catalog = mcp("reference", "2026-07-28", &tools).unwrap();
        let increment = catalog
            .tools
            .iter()
            .find(|tool| tool.name == "counter_increment")
            .unwrap();
        assert!(validate(increment, &json!({"amount":11})).is_err());
        assert!(validate(increment, &json!({"amount":1,"extra":true})).is_err());
        assert!(validate(increment, &json!({"amount":2})).is_ok());
    }
}

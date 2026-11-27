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

pub fn mcp(integration: &str, version: &str, tools: &Value) -> Result<Vec<Descriptor>> {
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
        let reference = integration == super::reference::ID;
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
    Ok(descriptors)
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
    pub unavailable: Vec<&'static str>,
    pub registry_size: usize,
    pub selection_us: u64,
    pub schema_tokens_estimate: usize,
}

pub fn select(catalog: &[Descriptor], input: &str, limit: usize) -> Selection {
    let started = std::time::Instant::now();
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
    ]);
    let memory = has(&[
        "remember", "recall", "memory", "memories", "recuerda", "memoria", "recupera",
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
    for name in ["github", "figma", "browser", "documents"] {
        if words.contains(name) && (inspect || exact.contains(name)) {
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
    if inspect && workspace {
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
    if (inspect && workspace || memory) && !catalog.iter().any(|tool| tool.provider == "builtin") {
        unavailable.push("approved workspace");
    }
    tools.truncate(limit.clamp(1, 6));
    Selection {
        intent: if !exact.is_empty() {
            "explicit selection"
        } else if inspect && has(&["counter", "contador"]) {
            "reference inspection"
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
    fn refuses_remote_schema_references_and_nonconforming_arguments() {
        let tools = super::super::reference::listing();
        let mut unsafe_tools = tools.clone();
        unsafe_tools["tools"][0]["inputSchema"]["$ref"] = json!("file:///private/example");
        assert_eq!(
            mcp("endpoint", "2026-07-28", &unsafe_tools).unwrap().len(),
            2
        );
        let catalog = mcp("reference", "2026-07-28", &tools).unwrap();
        let increment = catalog
            .iter()
            .find(|tool| tool.name == "counter_increment")
            .unwrap();
        assert!(validate(increment, &json!({"amount":11})).is_err());
        assert!(validate(increment, &json!({"amount":1,"extra":true})).is_err());
        assert!(validate(increment, &json!({"amount":2})).is_ok());
    }
}

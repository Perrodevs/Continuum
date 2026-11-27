use crate::{
    db::Result,
    provider::{ModelConfig, ProviderKind, ProviderManager},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const DEFAULT_CONTEXT: usize = 8192;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Task {
    Conversation,
    Planning,
    Coding,
    Debugging,
    Tests,
    Review,
    Tools,
    Summary,
}

#[derive(Clone, Serialize)]
pub struct Model {
    pub id: String,
    pub provider: ProviderKind,
    pub loaded: bool,
    pub runtime_id: Option<String>,
    pub advertised_context: Option<usize>,
    pub loaded_context: Option<usize>,
    pub model_bytes: Option<u64>,
    pub loaded_bytes: Option<u64>,
    pub tools_advertised: Option<bool>,
    pub accepted_contracts: u32,
    pub last_inference_ms: Option<u64>,
}

#[derive(Serialize)]
pub struct Inventory {
    pub models: Vec<Model>,
    pub unavailable: Vec<&'static str>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Route {
    pub config: ModelConfig,
    pub task: Task,
    pub reason: String,
    pub capacity_verified_by_provider: bool,
}

pub(crate) fn parse_inventory(
    provider: ProviderKind,
    installed: &Value,
    active: &Value,
) -> Result<Vec<Model>> {
    let list = installed["models"]
        .as_array()
        .ok_or("Provider did not return a model catalog.")?;
    let environment = active["models"].as_array();
    let positive = |value: &Value| value.as_u64().filter(|n| *n > 0);
    let context = |value: &Value| positive(value).and_then(|n| usize::try_from(n).ok());
    let mut models = Vec::new();
    for item in list.iter().take(256) {
        let studio = provider == ProviderKind::LmStudio;
        if studio && item["type"] != "llm" {
            continue;
        }
        let Some(id) = item[if studio { "key" } else { "name" }]
            .as_str()
            .filter(|id| !id.is_empty() && id.len() <= 250 && !id.chars().any(char::is_control))
        else {
            continue;
        };
        let loaded = if studio {
            item["loaded_instances"].as_array().and_then(|instances| {
                instances
                    .iter()
                    .find(|instance| instance["id"] == id)
                    .or_else(|| instances.first())
            })
        } else {
            environment.and_then(|items| {
                items
                    .iter()
                    .find(|candidate| candidate["name"] == id || candidate["model"] == id)
            })
        };
        let runtime_id = loaded
            .and_then(|instance| instance[if studio { "id" } else { "name" }].as_str())
            .filter(|name| {
                !name.is_empty() && name.len() <= 250 && !name.chars().any(char::is_control)
            });
        models.push(Model {
            id: id.to_owned(),
            provider,
            loaded: runtime_id.is_some(),
            runtime_id: runtime_id.map(str::to_owned),
            advertised_context: studio
                .then(|| context(&item["max_context_length"]))
                .flatten(),
            loaded_context: loaded.and_then(|instance| {
                if studio {
                    context(&instance["config"]["context_length"])
                } else {
                    context(&instance["context_length"])
                }
            }),
            model_bytes: positive(&item[if studio { "size_bytes" } else { "size" }]),
            loaded_bytes: if studio {
                None
            } else {
                loaded.and_then(|instance| positive(&instance["size"]))
            },
            tools_advertised: if studio {
                item["capabilities"]["trained_for_tool_use"].as_bool()
            } else {
                None
            },
            accepted_contracts: 0,
            last_inference_ms: None,
        });
    }
    Ok(models)
}

pub async fn inventory(providers: &ProviderManager) -> Inventory {
    let (studio, ollama) = tokio::join!(
        providers.intelligence_catalog(ProviderKind::LmStudio),
        providers.intelligence_catalog(ProviderKind::Ollama)
    );
    let mut models = Vec::new();
    let mut unavailable = Vec::new();
    for (provider, result) in [
        (ProviderKind::LmStudio, studio),
        (ProviderKind::Ollama, ollama),
    ] {
        match result {
            Ok(entries) => models.extend(entries),
            Err(_) => unavailable.push(provider.id()),
        }
    }
    Inventory {
        models,
        unavailable,
    }
}

pub fn local(config: &ModelConfig) -> Result<()> {
    if !matches!(
        config.provider,
        ProviderKind::LmStudio | ProviderKind::Ollama
    ) || config.endpoint.is_some()
        || config.model.trim().is_empty()
    {
        return Err("Select an installed model from local LM Studio or Ollama.".into());
    }
    crate::provider::validate_config(config)
}

pub fn route(
    inventory: &Inventory,
    task: Task,
    preferred: &ModelConfig,
    fallback: Option<&ModelConfig>,
) -> Result<Route> {
    local(preferred)?;
    let find = |config: &ModelConfig| {
        inventory.models.iter().find(|entry| {
            entry.provider == config.provider
                && entry.loaded
                && (entry.id == config.model || entry.runtime_id.as_deref() == Some(&config.model))
        })
    };
    // Automatic fallback is confined to the second, explicitly selected configuration.
    let (request, found, fallback_used) = if let Some(found) = find(preferred) {
        (preferred, found, false)
    } else {
        let fallback = fallback
            .ok_or("Selected local model is not loaded. Load it in its provider and retry.")?;
        local(fallback)?;
        (
            fallback,
            find(fallback)
                .ok_or("Neither approved local model is loaded. Load a model and retry.")?,
            true,
        )
    };
    if task == Task::Tools {
        return Err("Native tool routing requires a verified model capability. Use the existing scoped tool workflow.".into());
    }
    let context_limit = request
        .context_limit
        .min(found.advertised_context.unwrap_or(usize::MAX))
        .min(found.loaded_context.unwrap_or(DEFAULT_CONTEXT));
    if context_limit < 1024 {
        return Err("The provider reports insufficient context for this role.".into());
    }
    let mut config = request.clone();
    config.context_limit = context_limit;
    config.model = found
        .runtime_id
        .clone()
        .ok_or("Local model could not be resolved.")?;
    Ok(Route {
        config,
        task,
        capacity_verified_by_provider: found.loaded_context.is_some(),
        reason: if fallback_used {
            "Preferred model unavailable. Reused the explicitly approved loaded fallback."
        } else {
            "Reused the selected local model. Clamped context to available provider limits."
        }
        .into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn routes_loaded_models_and_respects_operator_scope_and_context() {
        let models = parse_inventory(ProviderKind::LmStudio,&json!({"models":[
            {"type":"llm","key":"local","max_context_length":32768,"loaded_instances":[{"id":"runtime","config":{"context_length":4096}}]},
            {"type":"llm","key":"offline","loaded_instances":[]},
            {"type":"embedding","key":"elt"}
        ]}),&Value::Null).unwrap();
        let inventory = Inventory {
            models,
            unavailable: vec![],
        };
        let mut selected = ModelConfig {
            model: "local".into(),
            ..Default::default()
        };
        let plan = route(&inventory, Task::Planning, &selected, None).unwrap();
        assert_eq!(plan.config.model, "runtime");
        assert_eq!(plan.config.context_limit, 4096);
        assert!(plan.capacity_verified_by_provider);
        let fallback = selected.clone();
        selected.model = "offline".into();
        assert!(route(&inventory, Task::Review, &selected, None).is_err());
        assert_eq!(
            route(&inventory, Task::Review, &selected, Some(&fallback))
                .unwrap()
                .config
                .model,
            "runtime"
        );
        assert!(route(&inventory, Task::Tools, &fallback, None).is_err());
        selected.provider = ProviderKind::OpenAi;
        assert!(route(&inventory, Task::Review, &selected, Some(&fallback)).is_err());
    }

    #[test]
    fn parses_ollama_residency_without_treating_installed_weights_as_loaded_memory() {
        let entries = parse_inventory(
            ProviderKind::Ollama,
            &json!({"models":[{"name":"installed","size":123},{"name":"ready","size":555}]}),
            &json!({"models":[{"name":"ready","size":1300,"context_length":2048}]}),
        )
        .unwrap();
        assert!(!entries[0].loaded);
        assert_eq!(entries[0].loaded_bytes, None);
        assert_eq!(entries[1].loaded_bytes, Some(1300));
        assert_eq!(entries[1].loaded_context, Some(2048));
    }
}

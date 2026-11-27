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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CapabilityProfile {
    pub tier: u8,
    pub minimum_context: usize,
    pub independent_verification: bool,
    pub observed_contracts: u32,
    pub last_inference_ms: Option<u64>,
}

impl Task {
    fn profile(self, observed_contracts: u32, last_inference_ms: Option<u64>) -> CapabilityProfile {
        let (tier, minimum_context, independent_verification) = match self {
            Self::Tools => (1, 1024, false),
            Self::Conversation | Self::Planning | Self::Summary => (2, 1024, false),
            Self::Review => (2, 1024, true),
            Self::Coding | Self::Debugging | Self::Tests => (3, 2048, true),
        };
        CapabilityProfile {
            tier,
            minimum_context,
            independent_verification,
            observed_contracts,
            last_inference_ms,
        }
    }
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
    pub format: Option<String>,
    pub quantization: Option<String>,
    pub architecture: Option<String>,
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
    #[serde(default)]
    pub capability: Option<CapabilityProfile>,
}

fn public_detail(value: &Value, key: Option<&str>) -> Option<String> {
    key.map_or(value, |key| &value[key])
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 80 && !s.chars().any(char::is_control))
        .map(str::to_owned)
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
            format: public_detail(
                &item[if studio { "format" } else { "details" }],
                if studio { None } else { Some("format") },
            ),
            quantization: if studio {
                public_detail(&item["quantization"], Some("name"))
            } else {
                public_detail(&item["details"], Some("quantization_level"))
            },
            architecture: if studio {
                public_detail(&item["architecture"], None)
            } else {
                public_detail(&item["details"], Some("family"))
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
    if task == Task::Tools {
        return Err("Native tool routing requires a verified model capability. Use the existing scoped tool workflow.".into());
    }
    let required = task.profile(0, None);
    let find = |config: &ModelConfig| {
        inventory.models.iter().find_map(|entry| {
            if entry.provider != config.provider
                || !entry.loaded
                || (entry.id != config.model && entry.runtime_id.as_deref() != Some(&config.model))
            {
                return None;
            }
            let context = config
                .context_limit
                .min(entry.advertised_context.unwrap_or(usize::MAX))
                .min(entry.loaded_context.unwrap_or(DEFAULT_CONTEXT));
            (context >= required.minimum_context).then_some((entry, context))
        })
    };
    let (request, (found, context_limit), fallback_used) = if let Some(found) = find(preferred) {
        (preferred, found, false)
    } else {
        let fallback = fallback.ok_or("Selected local model is not loaded with sufficient context. Load it in its provider and retry.")?;
        local(fallback)?;
        (
            fallback,
            find(fallback)
                .ok_or("Neither approved loaded model satisfies the context requirement.")?,
            true,
        )
    };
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
        capability: Some(task.profile(found.accepted_contracts,found.last_inference_ms)),
        reason: if fallback_used {
            "Preferred model unavailable or context is insufficient. Reused the explicitly approved loaded fallback."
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
    fn complexity_admits_only_an_explicit_loaded_fallback_with_sufficient_context() {
        let models = parse_inventory(ProviderKind::LmStudio, &json!({"models":[
            {"type":"llm","key":"short","loaded_instances":[{"id":"short","config":{"context_length":1024}}]},
            {"type":"llm","key":"long","loaded_instances":[{"id":"long","config":{"context_length":4096}}]}
        ]}),&Value::Null).unwrap();
        let inventory = Inventory {
            models,
            unavailable: vec![],
        };
        let config = |model: &str| ModelConfig {
            model: model.into(),
            ..Default::default()
        };
        assert!(route(&inventory, Task::Debugging, &config("short"), None).is_err());
        let allowed = route(
            &inventory,
            Task::Debugging,
            &config("short"),
            Some(&config("long")),
        )
        .unwrap();
        assert_eq!(allowed.config.model, "long");
        let profile = allowed.capability.unwrap();
        assert_eq!((profile.tier, profile.minimum_context), (3, 2048));
        assert!(profile.independent_verification);
        assert_eq!(
            route(
                &inventory,
                Task::Planning,
                &config("short"),
                Some(&config("long"))
            )
            .unwrap()
            .config
            .model,
            "short"
        );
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

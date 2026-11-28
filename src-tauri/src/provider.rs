use crate::db::Result;
use reqwest::{Client, Response};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    LmStudio,
    Ollama,
    Compatible,
    OpenAi,
    Anthropic,
}

impl ProviderKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::LmStudio => "lm_studio",
            Self::Ollama => "ollama",
            Self::Compatible => "compatible",
            Self::OpenAi => "open_ai",
            Self::Anthropic => "anthropic",
        }
    }
}

#[derive(Clone, Deserialize, Serialize)]
pub struct ModelConfig {
    pub provider: ProviderKind,
    pub model: String,
    pub context_limit: usize,
    #[serde(default)]
    pub endpoint: Option<String>,
    #[serde(default)]
    pub output_limit: Option<usize>,
}

impl Default for ModelConfig {
    fn default() -> Self {
        Self {
            provider: ProviderKind::LmStudio,
            model: String::new(),
            context_limit: 8192,
            endpoint: None,
            output_limit: None,
        }
    }
}

#[derive(Serialize)]
pub struct ModelMetadata {
    pub maximum: Option<usize>,
    pub loaded_context: Option<usize>,
    pub tools: Option<bool>,
    pub family: Option<String>,
    pub vocabulary_size: Option<usize>,
    pub reasoning_off: bool,
}

pub fn validate_config(config: &ModelConfig) -> Result<()> {
    if !(1024..=1_048_576).contains(&config.context_limit)
        || config.model.len() > 250
        || config
            .output_limit
            .is_some_and(|n| !(64..=524288).contains(&n))
    {
        return Err("Invalid context limit or model name.".into());
    }
    Adapter::for_kind(config.provider, config.endpoint.as_deref())?;
    Ok(())
}

#[derive(Clone, Serialize)]
pub struct PromptMessage {
    pub role: String,
    pub content: String,
}

#[derive(Clone)]
pub struct ProviderManager {
    client: Client,
    pub tokenizers: std::sync::Arc<crate::tokenizer::Registry>,
}

pub(crate) struct SetupCatalog {
    pub reachable: bool,
    pub model_list_complete: bool,
    pub loaded_list_complete: bool,
    pub models: Vec<crate::intelligence::models::Model>,
    pub embeddings_installed: bool,
    pub embeddings_loaded: bool,
}

impl ProviderManager {
    pub fn new() -> reqwest::Result<Self> {
        Ok(Self {
            tokenizers: std::sync::Arc::new(crate::tokenizer::Registry::new(None)),
            client: Client::builder()
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .connect_timeout(Duration::from_secs(4))
                .read_timeout(Duration::from_secs(180))
                .build()?,
        })
    }

    pub fn use_local_tokenizers(&mut self, root: std::path::PathBuf) {
        self.tokenizers = std::sync::Arc::new(crate::tokenizer::Registry::new(Some(root)));
    }

    pub async fn models(
        &self,
        provider: ProviderKind,
        endpoint: Option<&str>,
    ) -> Result<Vec<String>> {
        let adapter = Adapter::for_kind(provider, endpoint)?;
        if let Some(origin) = adapter.ollama_origin(provider) {
            return Ok(self.ollama_catalog(&origin).await?.into_iter().collect());
        }
        let mut response = checked(
            self.client
                .get(adapter.url(adapter.discovery))
                .timeout(Duration::from_secs(8))
                .send()
                .await,
        )?;
        let body = bounded_registry_body(&mut response).await?;
        if provider == ProviderKind::LmStudio {
            return lm_studio_chat_ids(&body);
        }
        let (list, field) = match provider {
            ProviderKind::Ollama => ("models", "name"),
            _ => ("data", "id"),
        };
        let mut models = body[list]
            .as_array()
            .ok_or("Missing model list.")?
            .iter()
            .filter_map(|model| model[field].as_str())
            .map(str::to_owned)
            .collect::<Vec<_>>();
        models.sort();
        models.dedup();
        Ok(models)
    }

    async fn ollama_catalog(&self, origin: &str) -> Result<std::collections::BTreeSet<String>> {
        let mut response = checked(
            self.client
                .get(format!("{origin}/api/tags"))
                .timeout(Duration::from_secs(5))
                .send()
                .await,
        )?;
        local_ollama_models(&bounded_registry_body(&mut response).await?)
    }

    async fn ollama_show(&self, origin: &str, model: &str) -> Result<Value> {
        let mut response = checked(
            self.client
                .post(format!("{origin}/api/show"))
                .json(&json!({"model":model}))
                .timeout(Duration::from_secs(5))
                .send()
                .await,
        )?;
        let metadata = bounded_registry_body(&mut response).await?;
        verify_ollama_metadata(&metadata)?;
        Ok(metadata)
    }

    // Only the trusted local daemon supplies the evidence. Never send prompt
    // content until both installed weights and non-remote metadata are present.
    async fn require_local_ollama(&self, adapter: &Adapter, config: &ModelConfig) -> Result<()> {
        if let Some(origin) = adapter.ollama_origin(config.provider) {
            let installed = self.ollama_catalog(&origin).await?;
            if !installed.contains(config.model.as_str())
                && (config
                    .model
                    .rsplit('/')
                    .next()
                    .is_some_and(|part| part.contains(':'))
                    || !installed.contains(&format!("{}:latest", config.model)))
            {
                return Err("Ollama must report installed local weights for this model. Select a local model and retry.".into());
            }
            self.ollama_show(&origin, &config.model).await?;
        }
        Ok(())
    }

    pub async fn intelligence_catalog(
        &self,
        provider: ProviderKind,
    ) -> Result<Vec<crate::intelligence::models::Model>> {
        if !matches!(provider, ProviderKind::LmStudio | ProviderKind::Ollama) {
            return Err("Only local default providers are supported in the model registry.".into());
        }
        let adapter = Adapter::for_kind(provider, None)?;
        let fetch = |path: &str| {
            self.client
                .get(adapter.url(path))
                .timeout(Duration::from_secs(4))
                .send()
        };
        let mut response = checked(fetch(adapter.discovery).await)?;
        let installed = bounded_registry_body(&mut response).await?;
        let active = if provider == ProviderKind::Ollama {
            let mut response = checked(fetch("/api/ps").await)?;
            bounded_registry_body(&mut response).await?
        } else {
            Value::Null
        };
        if provider == ProviderKind::Ollama {
            Ok(setup_models(provider, &installed, &active)?.models)
        } else {
            crate::intelligence::models::parse_inventory(provider, &installed, &active)
        }
    }

    // Discover standard loopback providers independently of application installation.
    // A supported endpoint can respond even when its catalog is unavailable.
    pub(crate) async fn setup_catalog(&self, provider: ProviderKind) -> SetupCatalog {
        let mut catalog = SetupCatalog {
            reachable: false,
            model_list_complete: false,
            loaded_list_complete: false,
            models: vec![],
            embeddings_installed: false,
            embeddings_loaded: false,
        };
        let Ok(adapter) = Adapter::for_kind(provider, None) else {
            return catalog;
        };
        let fetch = |path: &str| {
            self.client
                .get(adapter.url(path))
                .timeout(Duration::from_secs(4))
                .send()
        };
        let Ok(mut response) = fetch(adapter.discovery).await else {
            return catalog;
        };
        catalog.reachable = true;
        if !response.status().is_success() {
            return catalog;
        }
        let Ok(installed) = bounded_registry_body(&mut response).await else {
            return catalog;
        };
        let active = if provider == ProviderKind::Ollama {
            match checked(fetch("/api/ps").await) {
                Ok(mut response) => bounded_registry_body(&mut response).await.ok(),
                Err(_) => None,
            }
        } else {
            None
        };
        let active = active.as_ref().unwrap_or(&Value::Null);
        if let Ok(found) = setup_models(provider, &installed, active) {
            catalog.model_list_complete = found.model_list_complete;
            catalog.loaded_list_complete = found.loaded_list_complete;
            catalog.models = found.models;
            catalog.embeddings_installed = found.embeddings_installed;
            catalog.embeddings_loaded = found.embeddings_loaded;
        }
        catalog
    }

    pub async fn embeddings(&self, model: &str, input: &[String]) -> Result<Vec<Vec<f64>>> {
        #[derive(Deserialize)]
        struct Entry {
            index: usize,
            embedding: Vec<f64>,
        }
        #[derive(Deserialize)]
        struct Batch {
            data: Vec<Entry>,
        }
        let mut reply: Batch = checked(
            self.client
                .post("http://127.0.0.1:1234/v1/embeddings")
                .json(&json!({"model":model,"input":input}))
                .timeout(Duration::from_secs(10))
                .send()
                .await,
        )?
        .json()
        .await
        .map_err(|_| "Invalid local embedding response.")?;
        reply.data.sort_by_key(|entry| entry.index);
        if reply.data.len() != input.len()
            || reply.data.iter().enumerate().any(|(i, row)| {
                i != row.index
                    || row.embedding.is_empty()
                    || row.embedding.len() > 8192
                    || row.embedding.len() != reply.data[0].embedding.len()
            })
        {
            return Err("Local embedding response has unexpected dimensions.".into());
        }
        Ok(reply
            .data
            .into_iter()
            .map(|entry| entry.embedding)
            .collect())
    }

    pub async fn metadata(&self, config: &ModelConfig) -> Result<ModelMetadata> {
        let adapter = Adapter::for_kind(config.provider, config.endpoint.as_deref())?;
        let unknown = ModelMetadata {
            maximum: None,
            loaded_context: None,
            tools: None,
            family: None,
            vocabulary_size: None,
            reasoning_off: false,
        };
        let integer = |value: &Value| {
            value
                .as_u64()
                .and_then(|n| usize::try_from(n).ok())
                .filter(|n| *n > 0)
        };
        if config.provider == ProviderKind::Compatible {
            return Ok(unknown);
        }
        let body = if config.provider == ProviderKind::Ollama {
            self.ollama_show(&adapter.origin, &config.model).await?
        } else {
            let mut response = checked(
                self.client
                    .get(adapter.url(adapter.discovery))
                    .timeout(Duration::from_secs(5))
                    .send()
                    .await,
            )?;
            bounded_registry_body(&mut response).await?
        };
        if config.provider == ProviderKind::Ollama {
            let capabilities = body["capabilities"].as_array();
            if capabilities.is_some_and(|items| !items.iter().any(|v| v == "completion")) {
                return Err("The selected Ollama model does not advertise text completion.".into());
            }
            let family = body["model_info"]["general.architecture"].as_str();
            let architecture = family.unwrap_or("");
            let key = format!("{architecture}.context_length");
            let vocabulary_key = format!("{architecture}.vocab_size");
            return Ok(ModelMetadata {
                maximum: integer(&body["model_info"][key]),
                loaded_context: None,
                family: family.map(str::to_owned),
                vocabulary_size: integer(&body["model_info"][vocabulary_key]),
                reasoning_off: false,
                tools: capabilities.map(|items| items.iter().any(|v| v == "tools")),
            });
        }
        let model = lm_studio_model(&body, &config.model)
            .ok_or("LM Studio did not find this chat model.")?;
        Ok(ModelMetadata {
            maximum: integer(&model["max_context_length"]),
            family: model["architecture"].as_str().map(str::to_owned),
            vocabulary_size: None,
            loaded_context: model["loaded_instances"]
                .as_array()
                .and_then(|instances| instances.iter().find(|inst| inst["id"] == config.model))
                .and_then(|inst| integer(&inst["config"]["context_length"])),
            tools: model["capabilities"]["trained_for_tool_use"].as_bool(),
            reasoning_off: model["capabilities"]["reasoning"]["allowed_options"]
                .as_array()
                .is_some_and(|options| options.iter().any(|option| option == "off")),
        })
    }

    pub async fn stream(
        &self,
        config: &ModelConfig,
        messages: &[PromptMessage],
        reasoning_off: bool,
    ) -> Result<(Response, Decoder)> {
        self.open_stream(config, json!(messages), None, reasoning_off)
            .await
    }

    pub async fn structured(
        &self,
        config: &ModelConfig,
        messages: Value,
        schema: Option<Value>,
        reported: &mut ReportedUsage,
        termination: &mut Option<String>,
    ) -> Result<(String, ReportedUsage)> {
        let started = std::time::Instant::now();
        let (mut response, mut decoder) = self.open_stream(config, messages, schema, true).await?;
        let mut output = String::new();
        let mut limited = false;
        loop {
            let chunk = response
                .chunk()
                .await
                .map_err(|_| "Provider stream disconnected.")?;
            let frames = match chunk.as_ref() {
                Some(bytes) => decoder.push(bytes)?,
                None => decoder.finish()?,
            };
            for frame in frames {
                match frame {
                    Frame::FinishReason(reason) => *termination = Some(reason),
                    Frame::Text(text) => {
                        if reported.first_content_ms.is_none() && !text.trim().is_empty() {
                            reported.first_content_ms = Some(started.elapsed().as_millis() as u64);
                        }
                        if output.len() + text.len() > 192 * 1024 {
                            return Err("Structured proposal exceeded response size.".into());
                        }
                        output.push_str(&text);
                    }
                    Frame::Signal(StreamSignal::Length) => {
                        limited = true;
                        *termination = Some("length".into());
                    }
                    Frame::Done(usage) => {
                        reported.reasoning = usage.reasoning.or(reported.reasoning);
                        reported.input = usage.input.or(reported.input);
                        reported.output = usage.output.or(reported.output);
                        return if limited {
                            Err("The provider reached the output budget before finishing the structured proposal.".into())
                        } else if output.trim().is_empty() {
                            Err("The model returned no structured proposal.".into())
                        } else {
                            Ok((output, std::mem::take(reported)))
                        };
                    }
                    Frame::Usage(mut usage) => {
                        usage.first_content_ms = reported.first_content_ms;
                        *reported = usage;
                    }
                    Frame::Signal(StreamSignal::Filtered) => {
                        return Err("Provider filtered the structured response.".into())
                    }
                    Frame::Signal(_) => (),
                }
            }
            if chunk.is_none() {
                break;
            }
        }
        Err("Provider ended before completing the structured proposal.".into())
    }

    pub async fn native_reads(
        &self,
        config: &ModelConfig,
        messages: Value,
        tools: Value,
    ) -> Result<Vec<crate::agent_tool_stream::Call>> {
        let adapter = Adapter::for_kind(config.provider, config.endpoint.as_deref())?;
        self.require_local_ollama(&adapter, config).await?;
        let ollama = matches!(adapter.format, Format::Ndjson);
        let mut body =
            json!({"model":config.model,"messages":messages,"tools":tools,"stream":true});
        if ollama {
            body["options"] = json!({"num_ctx":config.context_limit,"num_predict":384});
        } else {
            body["max_tokens"] = json!(384);
            if config.provider == ProviderKind::LmStudio {
                body["reasoning_effort"] = json!("none");
            }
        }
        let mut response = checked(
            self.client
                .post(adapter.url(adapter.chat))
                .json(&body)
                .send()
                .await,
        )?;
        let mut decoder = crate::agent_tool_stream::ToolStream::default();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| "Native tool stream disconnected.")?
        {
            if decoder.push(&chunk, ollama)? {
                break;
            }
        }
        decoder.finish(ollama)
    }

    async fn open_stream(
        &self,
        config: &ModelConfig,
        messages: Value,
        schema: Option<Value>,
        reasoning_off: bool,
    ) -> Result<(Response, Decoder)> {
        let adapter = Adapter::for_kind(config.provider, config.endpoint.as_deref())?;
        self.require_local_ollama(&adapter, config).await?;
        let mut body = json!({"model":config.model,"messages":messages,"stream":true});
        match adapter.format {
            Format::Sse => {
                body["max_tokens"] = json!(output_budget(config.context_limit, config.output_limit))
            }
            Format::Ndjson => {
                body["options"] = json!({"num_ctx":config.context_limit,"num_predict":output_budget(config.context_limit, config.output_limit)});
            }
        }
        if config.provider == ProviderKind::LmStudio {
            body["stream_options"] = json!({"include_usage":true});
            if reasoning_off {
                body["reasoning_effort"] = json!("none");
            }
        }
        let constrained = schema.is_some() && config.provider != ProviderKind::Compatible;
        if let Some(schema) = schema {
            match config.provider {
                ProviderKind::Ollama => body["format"] = schema,
                ProviderKind::LmStudio => {
                    body["response_format"] = json!({"type":"json_schema","json_schema":{"name":"continuum_plan","strict":true,"schema":schema}})
                }
                _ => (),
            }
        }
        let received = self
            .client
            .post(adapter.url(adapter.chat))
            .json(&body)
            .send()
            .await;
        if constrained
            && received
                .as_ref()
                .is_ok_and(|response| matches!(response.status().as_u16(), 400 | 422))
        {
            return Err("Provider rejected the structured output format.".into());
        }
        let response = checked(received)?;
        Ok((
            response,
            Decoder {
                format: adapter.format,
                pending: Vec::new(),
            },
        ))
    }
}

fn is_remote_ollama(entry: &Value) -> bool {
    ["remote_host", "remote_model"].iter().any(|key| {
        let field = &entry[*key];
        !field.is_null() && !field.as_str().is_some_and(str::is_empty)
    })
}

fn local_ollama_models(catalog: &Value) -> Result<std::collections::BTreeSet<String>> {
    Ok(catalog["models"]
        .as_array()
        .ok_or("Missing Ollama model list.")?
        .iter()
        .take(256)
        .filter(|entry| {
            entry["size"].as_u64().is_some_and(|bytes| bytes > 0) && !is_remote_ollama(entry)
        })
        .filter_map(|entry| {
            entry["name"]
                .as_str()
                .filter(|name| valid_registry_identifier(name))
                .map(str::to_owned)
        })
        .collect())
}

fn verify_ollama_metadata(metadata: &Value) -> Result<()> {
    if is_remote_ollama(metadata) || !metadata["model_info"].is_object() {
        return Err(
            "Ollama did not verify a local model. Cloud-backed inference is disabled.".into(),
        );
    }
    Ok(())
}

#[test]
fn ollama_boundary_rejects_remote_and_unverifiable_entries() {
    let list = json!({"models":[
        {"name":"fixture:latest","size":1024},
        {"name":"remote:latest","size":1024,"remote_host":"synthetic.invalid"},
        {"name":"alias:latest","size":1024,"remote_model":"remote"},
        {"name":"unknown:latest","size":0},
        {"name":"invalid:latest","size":1024,"remote_host":true}
    ]});
    assert_eq!(
        local_ollama_models(&list).unwrap(),
        ["fixture:latest".to_owned()].into_iter().collect()
    );
    assert!(verify_ollama_metadata(&json!({"model_info":{}})).is_ok());
    assert!(verify_ollama_metadata(&json!({"model_info":{},"remote_model":"synthetic"})).is_err());
    assert!(verify_ollama_metadata(&json!({})).is_err());
}

fn setup_models(provider: ProviderKind, installed: &Value, active: &Value) -> Result<SetupCatalog> {
    const MAX_ROWS: usize = 256;
    let is_studio = provider == ProviderKind::LmStudio;
    let entries = installed["models"]
        .as_array()
        .ok_or("Provider did not return a model catalog.")?;
    let mut models = crate::intelligence::models::parse_inventory(provider, installed, active)?;
    let embeddings = || {
        entries.iter().take(MAX_ROWS).filter(|entry| {
            entry["type"] == "embedding"
                && entry["key"].as_str().is_some_and(valid_registry_identifier)
        })
    };
    let embeddings_installed = is_studio && embeddings().next().is_some();
    let embeddings_loaded = is_studio
        && embeddings().any(|entry| {
            entry["loaded_instances"]
                .as_array()
                .is_some_and(|instances| {
                    instances.iter().any(|instance| {
                        instance["id"]
                            .as_str()
                            .is_some_and(valid_registry_identifier)
                    })
                })
        });
    if !is_studio {
        let local = local_ollama_models(installed)?;
        models.retain(|entry| local.contains(entry.id.as_str()));
    }
    let model_list_complete = entries.len() <= MAX_ROWS;
    let loaded_list_complete = if is_studio {
        model_list_complete
            && entries
                .iter()
                .filter(|entry| matches!(entry["type"].as_str(), Some("llm" | "embedding")))
                .all(|entry| entry["loaded_instances"].is_array())
    } else {
        active["models"].is_array()
    };
    Ok(SetupCatalog {
        reachable: true,
        model_list_complete,
        loaded_list_complete,
        models,
        embeddings_installed,
        embeddings_loaded,
    })
}

fn valid_registry_identifier(id: &str) -> bool {
    !id.is_empty() && id.len() <= 250 && !id.chars().any(char::is_control)
}

async fn bounded_registry_body(response: &mut Response) -> Result<Value> {
    let mut data = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "Local registry disconnected.")?
    {
        if data.len() + chunk.len() > 1024 * 1024 {
            return Err("Local model registry response is too large.".into());
        }
        data.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&data).map_err(|_| "Invalid local model registry.".into())
}

pub fn output_budget(limit: usize, configured: Option<usize>) -> usize {
    crate::context_budget::output_reserve(limit, configured)
}

struct Adapter {
    origin: String,
    discovery: &'static str,
    chat: &'static str,
    format: Format,
}

impl Adapter {
    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.origin)
    }

    fn ollama_origin(&self, provider: ProviderKind) -> Option<String> {
        if provider == ProviderKind::Ollama {
            return Some(self.origin.clone());
        }
        let url = reqwest::Url::parse(&self.origin).ok()?;
        (provider == ProviderKind::Compatible && url.port() == Some(11434))
            .then(|| url.origin().ascii_serialization())
    }

    fn for_kind(kind: ProviderKind, endpoint: Option<&str>) -> Result<Self> {
        match kind {
            ProviderKind::LmStudio => Ok(Self {
                origin: "http://127.0.0.1:1234".into(),
                discovery: "/api/v1/models",
                chat: "/v1/chat/completions",
                format: Format::Sse,
            }),
            ProviderKind::Ollama => Ok(Self {
                origin: "http://127.0.0.1:11434".into(),
                discovery: "/api/tags",
                chat: "/api/chat",
                format: Format::Ndjson,
            }),
            ProviderKind::Compatible => Ok(Self {
                origin: local_endpoint(endpoint)?,
                discovery: "/models",
                chat: "/chat/completions",
                format: Format::Sse,
            }),
            _ => Err("This provider is planned for a later release.".into()),
        }
    }
}

fn lm_studio_chat_models(body: &Value) -> Option<impl Iterator<Item = &Value> + Clone> {
    Some(
        body["models"]
            .as_array()?
            .iter()
            .filter(|model| model["type"] == "llm"),
    )
}

fn lm_studio_instances(model: &Value) -> impl Iterator<Item = &Value> {
    model["loaded_instances"].as_array().into_iter().flatten()
}

fn lm_studio_chat_ids(body: &Value) -> Result<Vec<String>> {
    let models = lm_studio_chat_models(body).ok_or("Missing model list.")?;
    Ok(models
        .flat_map(|model| {
            std::iter::once(&model["key"])
                .chain(lm_studio_instances(model).map(|instance| &instance["id"]))
        })
        .filter_map(Value::as_str)
        .filter(|id| valid_registry_identifier(id))
        .map(str::to_owned)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect())
}

fn lm_studio_model<'a>(body: &'a Value, id: &str) -> Option<&'a Value> {
    let mut chat = lm_studio_chat_models(body)?;
    chat.clone()
        .find(|model| lm_studio_instances(model).any(|instance| instance["id"] == id))
        .or_else(|| chat.find(|model| model["key"] == id))
}

#[cfg(test)]
#[test]
fn setup_catalog_keeps_chat_and_embeddings_separate_and_requires_local_ollama_weights() {
    let studio = setup_models(
        ProviderKind::LmStudio,
        &json!({"models":[
            {"type":"llm","key":"chat","size_bytes":123,"loaded_instances":[]},
            {"type":"embedding","key":"semantic","size_bytes":50,"loaded_instances":[{"id":"semantic"}]}
        ]}),
        &Value::Null,
    ).unwrap();
    assert_eq!(studio.models[0].id, "chat");
    assert!(!studio.models[0].loaded);
    assert!(studio.embeddings_installed && studio.embeddings_loaded && studio.loaded_list_complete);
    let ollama = setup_models(
        ProviderKind::Ollama,
        &json!({"models":[
            {"name":"missing-size"},
            {"name":"cloud","size":200,"remote_host":"example.invalid"},
            {"name":"observed","size":456}
        ]}),
        &Value::Null,
    )
    .unwrap();
    assert_eq!(
        ollama
            .models
            .iter()
            .map(|entry| entry.id.as_str())
            .collect::<Vec<_>>(),
        ["observed"]
    );
    assert!(!ollama.embeddings_installed && !ollama.loaded_list_complete);
}

#[cfg(test)]
#[test]
fn lm_studio_metadata_matches_the_exact_loaded_alias() {
    let list = json!({"models":[
        {"type":"embedding","key":"preview-alias"},
        {"type":"llm","key":"other","loaded_instances":[{"id":"other"}]},
        {"type":"llm","key":"qwen/qwen3.5-9b",
         "capabilities":{"reasoning":{"allowed_options":["off","on"]}},
         "loaded_instances":[{"id":"preview-alias","config":{"context_length":8192}}]}
    ]});
    let found = lm_studio_model(&list, "preview-alias").unwrap();
    assert_eq!(found["key"], "qwen/qwen3.5-9b");
    assert_eq!(
        found["loaded_instances"][0]["config"]["context_length"],
        8192
    );
    assert_eq!(lm_studio_model(&list, "qwen/qwen3.5-9b"), Some(found));
    assert!(lm_studio_model(&list, "missing").is_none());
}

#[cfg(test)]
#[test]
fn lm_studio_discovery_lists_loaded_chat_aliases_and_installed_chat_keys() {
    let catalog = json!({"models":[
        {"type":"embedding","key":"emb","loaded_instances":[{"id":"emb-alias"}]},
        {"type":"llm","key":"cold","loaded_instances":[]},
        {"type":"llm","key":"base","loaded_instances":[{"id":"base"},{"id":"chat-a"},{"id":"chat-b"},{"id":""},{"id":"invalid\nidentifier"}]}
    ]});
    assert_eq!(
        lm_studio_chat_ids(&catalog).unwrap(),
        ["base", "chat-a", "chat-b", "cold"]
    );
    assert!(lm_studio_chat_ids(&json!({"data":[]})).is_err());
}

fn local_endpoint(endpoint: Option<&str>) -> Result<String> {
    let url = reqwest::Url::parse(endpoint.unwrap_or("http://127.0.0.1:1234/v1"))
        .map_err(|_| "Invalid local endpoint URL.")?;
    let valid_host = matches!(url.host(),Some(url::Host::Ipv4(ip)) if ip.is_loopback())
        || matches!(url.host(),Some(url::Host::Ipv6(ip)) if ip.is_loopback());
    if !valid_host
        || !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || url.path().trim_end_matches('/') != "/v1"
    {
        return Err("Enter a loopback address with /v1, e.g. http://127.0.0.1:1234/v1. Credentials are unsupported.".into());
    }
    Ok(url.as_str().trim_end_matches('/').into())
}

fn checked(response: reqwest::Result<Response>) -> Result<Response> {
    let response = response.map_err(|error| {
        if error.is_timeout() {
            "Provider request timed out."
        } else {
            "Could not communicate with the local provider."
        }
    })?;
    if !response.status().is_success() {
        return Err(format!(
            "Provider returned HTTP {}. Check the server and selected model.",
            response.status().as_u16()
        ));
    }
    Ok(response)
}

#[derive(Clone, Copy)]
enum Format {
    Sse,
    Ndjson,
}

pub struct Decoder {
    format: Format,
    pending: Vec<u8>,
}

pub enum Frame {
    Text(String),
    Done(ReportedUsage),
    Usage(ReportedUsage),
    Signal(StreamSignal),
    FinishReason(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StreamSignal {
    Reasoning,
    Tools,
    Length,
    Filtered,
}

#[derive(Default)]
pub struct ReportedUsage {
    pub first_content_ms: Option<u64>,
    pub input: Option<u64>,
    pub output: Option<u64>,
    pub reasoning: Option<u64>,
}

impl Decoder {
    pub fn push(&mut self, chunk: &[u8]) -> Result<Vec<Frame>> {
        self.pending.extend_from_slice(chunk);
        let mut frames = Vec::new();
        let mut offset = 0;
        while let Some(length) = self.pending[offset..]
            .iter()
            .position(|byte| *byte == b'\n')
        {
            if length > 1024 * 1024 {
                return Err("Provider frame is too large.".into());
            }
            let end = offset + length;
            decode(self.format, &self.pending[offset..end], &mut frames)?;
            offset = end + 1;
        }
        self.pending.drain(..offset);
        if self.pending.len() > 1024 * 1024 {
            return Err("Provider frame is too large.".into());
        }
        Ok(frames)
    }

    pub fn finish(&mut self) -> Result<Vec<Frame>> {
        let mut frames = Vec::new();
        decode(self.format, &std::mem::take(&mut self.pending), &mut frames)?;
        Ok(frames)
    }
}

fn decode(format: Format, line: &[u8], frames: &mut Vec<Frame>) -> Result<()> {
    let line = std::str::from_utf8(line)
        .map_err(|_| "Invalid UTF-8 in provider stream.")?
        .trim();
    let payload = match format {
        Format::Sse => line.strip_prefix("data:").unwrap_or("").trim(),
        Format::Ndjson => line,
    };
    if payload.is_empty() {
        return Ok(());
    }
    if matches!(format, Format::Sse) && payload == "[DONE]" {
        frames.push(Frame::Done(ReportedUsage::default()));
        return Ok(());
    }
    let value: Value =
        serde_json::from_str(payload).map_err(|_| "Invalid provider stream frame.")?;
    if value.get("error").is_some_and(|error| !error.is_null()) {
        return Err("Provider reported a generation error.".into());
    }
    let (message, reason) = match format {
        Format::Sse => (
            &value["choices"][0]["delta"],
            &value["choices"][0]["finish_reason"],
        ),
        Format::Ndjson => (&value["message"], &value["done_reason"]),
    };
    if ["reasoning_content", "reasoning", "thinking"]
        .iter()
        .any(|key| message[*key].as_str().is_some_and(|s| !s.is_empty()))
    {
        frames.push(Frame::Signal(StreamSignal::Reasoning));
    }
    if message["tool_calls"]
        .as_array()
        .is_some_and(|calls| !calls.is_empty())
        || matches!(reason.as_str(), Some("tool_calls" | "function_call"))
    {
        frames.push(Frame::Signal(StreamSignal::Tools));
    }
    if let Some(reason @ ("stop" | "tool_calls" | "function_call" | "content_filter")) =
        reason.as_str()
    {
        frames.push(Frame::FinishReason(reason.to_owned()));
    }
    match reason.as_str() {
        Some("length") => frames.push(Frame::Signal(StreamSignal::Length)),
        Some("content_filter") => frames.push(Frame::Signal(StreamSignal::Filtered)),
        _ => (),
    }
    if let Some(text) = message["content"].as_str().filter(|text| !text.is_empty()) {
        frames.push(Frame::Text(text.into()));
    }
    if let Some(usage) = value.get("usage").filter(|v| v.is_object()) {
        frames.push(Frame::Usage(ReportedUsage {
            first_content_ms: None,
            input: usage["prompt_tokens"].as_u64(),
            output: usage["completion_tokens"].as_u64(),
            reasoning: usage["completion_tokens_details"]["reasoning_tokens"].as_u64(),
        }));
    }
    if matches!(format, Format::Ndjson) && value["done"] == true {
        frames.push(Frame::Done(ReportedUsage {
            first_content_ms: None,
            input: value["prompt_eval_count"].as_u64(),
            output: value["eval_count"].as_u64(),
            reasoning: None,
        }));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_fragmented_unicode_sse_and_done() {
        let mut decoder = Decoder {
            format: Format::Sse,
            pending: Vec::new(),
        };
        let data = "data: {\"choices\":[{\"delta\":{\"content\":\"Sí\"}}]}\r\n\r\ndata: [DONE]\n";
        let split = data.find('í').unwrap() + 1;
        assert!(decoder.push(&data.as_bytes()[..split]).unwrap().is_empty());
        let frames = decoder.push(&data.as_bytes()[split..]).unwrap();
        assert!(matches!(&frames[..], [Frame::Text(s), Frame::Done(_)] if s == "Sí"));
    }

    #[test]
    fn emits_content_and_usage_together_and_finishes_without_trailing_newline() {
        let mut decoder = Decoder {
            format: Format::Sse,
            pending: Vec::new(),
        };
        let frames = decoder.push(br#"data: {"choices":[{"delta":{"content":"Yes","reasoning_content":"hidden"}}],"usage":{"prompt_tokens":18}}
data: [DONE]"#).unwrap();
        assert!(
            matches!(&frames[..], [Frame::Signal(StreamSignal::Reasoning),Frame::Text(text),Frame::Usage(usage)] if text=="Yes" && usage.input==Some(18))
        );
        assert!(matches!(&decoder.finish().unwrap()[..], [Frame::Done(_)]));
        let mut decoder = Decoder {
            format: Format::Ndjson,
            pending: Vec::new(),
        };
        assert!(
            matches!(&decoder.push(b"{\"message\":{\"content\":\"answer\"},\"done\":true}\n").unwrap()[..],
            [Frame::Text(text),Frame::Done(_)] if text=="answer")
        );
    }

    #[test]
    fn distinguishes_reasoning_tool_calls_and_output_limit_from_visible_text() {
        let mut decoder = Decoder {
            format: Format::Sse,
            pending: Vec::new(),
        };
        let frames = decoder
            .push(
                br#"data: {"choices":[{"delta":{"reasoning_content":"hidden"}}]}
data: {"choices":[{"delta":{"tool_calls":[{"index":0}]},"finish_reason":"length"}]}
data: [DONE]
"#,
            )
            .unwrap();
        assert!(matches!(
            &frames[..],
            [
                Frame::Signal(StreamSignal::Reasoning),
                Frame::Signal(StreamSignal::Tools),
                Frame::Signal(StreamSignal::Length),
                Frame::Done(_)
            ]
        ));
    }

    #[test]
    fn length_and_followup_usage_are_independent_frames() {
        let mut decoder = Decoder {
            format: Format::Sse,
            pending: vec![],
        };
        let frames=decoder.push(br#"data: {"choices":[{"finish_reason":"length","delta":{}}]}
data: {"choices":[],"usage":{"prompt_tokens":204,"completion_tokens":512,"completion_tokens_details":{"reasoning_tokens":398}}}
data: [DONE]
"#).unwrap();
        assert!(
            matches!(&frames[..],[Frame::Signal(StreamSignal::Length),Frame::Usage(u),Frame::Done(_)] if u.input==Some(204) && u.output==Some(512) && u.reasoning==Some(398))
        );
    }

    #[test]
    fn ndjson_rejects_stream_error() {
        let mut decoder = Decoder {
            format: Format::Ndjson,
            pending: Vec::new(),
        };
        assert!(matches!(
            &decoder
                .push(b"{\"message\":{\"content\":\"hi\"}}\n{\"done\":true}\n")
                .unwrap()[..],
            [Frame::Text(_), Frame::Done(_)]
        ));
        assert!(decoder.push(b"{\"error\":\"failed\"}\n").is_err());
    }
    #[test]
    fn compatible_endpoint_rejects_remote_hosts_and_embedded_secrets() {
        for url in [
            "http://example.com/v1",
            "http://alice:secret@127.0.0.1/v1",
            "http://127.0.0.1/v1?token=secret",
            "http://127.0.0.1.example.com/v1",
            "http://127.0.0.1/v1#secret",
        ] {
            assert!(local_endpoint(Some(url)).is_err());
        }
        assert_eq!(
            local_endpoint(Some("http://[::1]:8080/v1/")).unwrap(),
            "http://[::1]:8080/v1"
        );
    }
}

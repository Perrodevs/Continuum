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
        let response = checked(
            self.client
                .get(adapter.url(adapter.discovery))
                .timeout(Duration::from_secs(8))
                .send()
                .await,
        )?;
        let body: Value = response
            .json()
            .await
            .map_err(|_| "Invalid model discovery response.")?;
        let (list, field) = match provider {
            ProviderKind::LmStudio => ("models", "key"),
            ProviderKind::Ollama => ("models", "name"),
            _ => ("data", "id"),
        };
        let mut models = body[list]
            .as_array()
            .ok_or("Missing model list.")?
            .iter()
            .filter(|model| provider != ProviderKind::LmStudio || model["type"] == "llm")
            .filter_map(|model| model[field].as_str())
            .map(str::to_owned)
            .collect::<Vec<_>>();
        models.sort();
        models.dedup();
        Ok(models)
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
        let request = match config.provider {
            ProviderKind::LmStudio => self.client.get(adapter.url(adapter.discovery)),
            ProviderKind::Ollama => self
                .client
                .post(adapter.url("/api/show"))
                .json(&json!({"model":config.model})),
            _ => return Ok(unknown),
        };
        let body: Value = checked(request.timeout(Duration::from_secs(5)).send().await)?
            .json()
            .await
            .map_err(|_| "Invalid model metadata.")?;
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
                tools: capabilities.map(|items| items.iter().any(|v| v == "tools")),
            });
        }
        let model = body["models"]
            .as_array()
            .and_then(|items| {
                items
                    .iter()
                    .find(|m| m["key"] == config.model && m["type"] == "llm")
            })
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
        })
    }

    pub async fn stream(
        &self,
        config: &ModelConfig,
        messages: &[PromptMessage],
    ) -> Result<(Response, Decoder)> {
        self.open_stream(config, json!(messages), None).await
    }

    pub async fn structured(
        &self,
        config: &ModelConfig,
        messages: Value,
        schema: Value,
    ) -> Result<String> {
        let (mut response, mut decoder) = self.open_stream(config, messages, Some(schema)).await?;
        let mut output = String::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| "Provider stream disconnected.")?
        {
            for frame in decoder.push(&chunk)? {
                match frame {
                    Frame::Text(text) => {
                        if output.len() + text.len() > 192 * 1024 {
                            return Err("Structured proposal exceeded response size.".into());
                        }
                        output.push_str(&text);
                    }
                    Frame::Done(_) => {
                        return if output.trim().is_empty() {
                            Err("The model returned no structured proposal.".into())
                        } else {
                            Ok(output)
                        }
                    }
                    Frame::Usage(_) => (),
                }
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
    ) -> Result<(Response, Decoder)> {
        let adapter = Adapter::for_kind(config.provider, config.endpoint.as_deref())?;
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
        }
        if let Some(schema) = schema {
            match config.provider {
                ProviderKind::LmStudio => {
                    body["reasoning_effort"] = json!("none");
                }
                ProviderKind::Ollama => body["format"] = schema,
                _ => (),
            }
        }
        let response = checked(
            self.client
                .post(adapter.url(adapter.chat))
                .json(&body)
                .send()
                .await,
        )?;
        Ok((
            response,
            Decoder {
                format: adapter.format,
                pending: Vec::new(),
            },
        ))
    }
}

pub fn output_budget(limit: usize, configured: Option<usize>) -> usize {
    configured
        .unwrap_or_else(|| (limit / 4).min(2048))
        .min(limit / 2)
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
}

#[derive(Default)]
pub struct ReportedUsage {
    pub input: Option<u64>,
    pub output: Option<u64>,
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
            let end = offset + length;
            if let Some(frame) = decode(self.format, &self.pending[offset..end])? {
                frames.push(frame);
            }
            offset = end + 1;
        }
        self.pending.drain(..offset);
        if self.pending.len() > 1024 * 1024 {
            return Err("Provider frame is too large.".into());
        }
        Ok(frames)
    }
}

fn decode(format: Format, line: &[u8]) -> Result<Option<Frame>> {
    let line = std::str::from_utf8(line)
        .map_err(|_| "Invalid UTF-8 in provider stream.")?
        .trim();
    if line.is_empty() {
        return Ok(None);
    }
    let payload = match format {
        Format::Sse => match line.strip_prefix("data:") {
            Some(data) => data.trim(),
            None => return Ok(None),
        },
        Format::Ndjson => line,
    };
    if matches!(format, Format::Sse) && payload == "[DONE]" {
        return Ok(Some(Frame::Done(ReportedUsage::default())));
    }
    let value: Value =
        serde_json::from_str(payload).map_err(|_| "Invalid provider stream frame.")?;
    if value.get("error").is_some_and(|error| !error.is_null()) {
        return Err("Provider reported a generation error.".into());
    }
    if matches!(format, Format::Ndjson) && value["done"] == true {
        return Ok(Some(Frame::Done(ReportedUsage {
            input: value["prompt_eval_count"].as_u64(),
            output: value["eval_count"].as_u64(),
        })));
    }
    if let Some(usage) = value.get("usage").filter(|v| v.is_object()) {
        return Ok(Some(Frame::Usage(ReportedUsage {
            input: usage["prompt_tokens"].as_u64(),
            output: usage["completion_tokens"].as_u64(),
        })));
    }
    let content = match format {
        Format::Sse => &value["choices"][0]["delta"]["content"],
        Format::Ndjson => &value["message"]["content"],
    };
    Ok(content
        .as_str()
        .filter(|text| !text.is_empty())
        .map(|text| Frame::Text(text.into())))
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

use super::{Definition, COMMUNICATION_BOUNDARY};
use crate::{
    chat::{self, Generation},
    db::Result,
    execution::runtime,
    intelligence::{resources, Scheduler},
    provider::{self, ModelConfig, PromptMessage, ProviderManager},
};
use serde::Serialize;
use std::time::{Duration, Instant};

const MAX_PROMPT_BYTES: usize = 1_200;
const PREVIEW_SLOT: i64 = -1;

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Queued,
    Started {
        personality_tokens: usize,
        estimated_input: usize,
        context: usize,
        composition_us: u64,
    },
    Text {
        text: String,
    },
}

#[derive(Serialize)]
pub struct Receipt {
    status: &'static str,
    duration_ms: u64,
    input_tokens: Option<u64>,
    output_tokens: Option<u64>,
}

#[derive(Default)]
pub struct Preview(Generation);

impl Preview {
    pub fn cancel(&self, id: i64) -> Result<()> {
        if id < 1 {
            return Err("Invalid preview request ID.".into());
        }
        self.0.stop(id)
    }

    pub async fn run(
        &self,
        scheduler: &Scheduler,
        generation: &Generation,
        runtime: &runtime::Manager,
        providers: &ProviderManager,
        request: Request,
        emit: impl Fn(Event) -> Result<()>,
    ) -> Result<Receipt> {
        let Request {
            id,
            definition,
            prompt,
            mut config,
        } = request;
        if id < 1 || prompt.trim().is_empty() || prompt.len() > MAX_PROMPT_BYTES {
            return Err("Enter a preview prompt up to 1,200 UTF-8 bytes.".into());
        }
        definition.validate()?;
        provider::validate_config(&config)?;
        if config.model.trim().is_empty() {
            return Err("Select a local model first.".into());
        }
        let (_ticket, cancel) = self.0.start(id)?;
        emit(Event::Queued)?;
        let mut output = chat::StreamOutput::default();
        let start = Instant::now();
        let duration = || start.elapsed().as_millis().try_into().unwrap_or(u64::MAX);
        let status = tokio::select! {
            biased;
            _ = cancel.cancelled() => "cancelled",
            result = async {
                let (_queue, (_active, _generation_cancel)) = scheduler.model_slot(generation, PREVIEW_SLOT).await?;
                let admit = || runtime.when_idle(|| resources::admit(&resources::sample(), false));
                admit()?;
                tokio::time::timeout(Duration::from_secs(75), async {
                    let metadata = providers.metadata(&config).await.ok();
                    if let Some(limit) = metadata.as_ref().and_then(|m| m.loaded_context.or(m.maximum)) {
                        config.context_limit = config.context_limit.min(limit);
                    }
                    if config.context_limit < 1024 {
                        return Err("This local model has too little active context for a preview.".into());
                    }
                    config.output_limit = Some(config.output_limit.unwrap_or(640).min(640).min(config.context_limit / 2));
                    let reasoning_off = metadata.as_ref().is_some_and(|m| m.reasoning_off);
                    let counter = providers.tokenizers.checked(&config, metadata.and_then(|m| m.vocabulary_size));
                    let composition_started = Instant::now();
                    let style = definition.instruction();
                    let system = format!("{COMMUNICATION_BOUNDARY}\n\nThis is an isolated writing preview. Answer the example prompt. No tools, memory or workspace data are available.\n\n{style}");
                    let personality_tokens = counter.count(&style);
                    let estimated_input = 16 + counter.count(&system) + counter.count(&prompt);
                    let composition_us = composition_started.elapsed().as_micros().try_into().unwrap_or(u64::MAX);
                    let reserved = provider::output_budget(config.context_limit, config.output_limit);
                    if estimated_input > crate::context_budget::input_capacity(config.context_limit, reserved, 0) {
                        return Err("The preview exceeds the model context budget. Shorten the example prompt.".into());
                    }
                    admit()?;
                    emit(Event::Started { personality_tokens, estimated_input, context: config.context_limit, composition_us })?;
                    let messages = [
                        PromptMessage { role: "system".into(), content: system },
                        PromptMessage { role: "user".into(), content: prompt },
                    ];
                    chat::response_stream(providers, &config, (&messages, reasoning_off), &mut output, 32_768,
                        |_, text| emit(Event::Text { text })).await
                }).await.map_err(|_| "The personality preview reached its deadline.")?
            } => result?,
        };
        Ok(Receipt {
            status,
            duration_ms: duration(),
            input_tokens: output.reported.input,
            output_tokens: output.reported.output,
        })
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    id: i64,
    definition: Definition,
    prompt: String,
    config: ModelConfig,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::personality::{builtin, PRESETS};
    use std::cell::RefCell;

    #[tokio::test]
    async fn cancelling_while_queued_releases_the_shared_inference_slot() {
        let preview = Preview::default();
        let scheduler = Scheduler::default();
        let generation = Generation::default();
        let held = generation.start(17).unwrap();
        let providers = ProviderManager::new().unwrap();
        let receipt = preview
            .run(
                &scheduler,
                &generation,
                &runtime::Manager::default(),
                &providers,
                Request {
                    id: 1,
                    definition: builtin("minimal").unwrap().definition,
                    prompt: "An example".into(),
                    config: ModelConfig {
                        model: "validation-only".into(),
                        ..Default::default()
                    },
                },
                |event| {
                    assert!(matches!(event, Event::Queued));
                    preview.cancel(1)
                },
            )
            .await
            .unwrap();
        assert_eq!(receipt.status, "cancelled");
        drop(held);
        assert!(generation.start(18).is_ok());
    }

    fn measure_reconstruction() {
        let db = crate::db::Database::open(std::path::Path::new(":memory:")).unwrap();
        let conn = db.lock().unwrap();
        conn.execute(
            "INSERT INTO conversations(id,title,mode) VALUES(1,'Fixture','chat')",
            [],
        )
        .unwrap();
        for (index, speaker, content) in (1..=13).map(|index| {
            let speaker = if index % 2 == 0 { "assistant" } else { "user" };
            (
                index,
                speaker,
                format!(
                    "Synthetic {speaker} turn {index}: {}",
                    "bounded context ".repeat(24)
                ),
            )
        }) {
            conn.execute("INSERT INTO messages(id,conversation_id,role,content,status) VALUES(?1,1,?2,?3,'complete')",
                rusqlite::params![index, speaker, content]).unwrap();
        }
        let counter = crate::tokenizer::Counter::default();
        let mut durations = Vec::new();
        for _ in 0..51 {
            let start = Instant::now();
            let prompt = crate::context::reconstruct_counted(
                &conn,
                1,
                13,
                8192,
                None,
                &Default::default(),
                &counter,
            )
            .unwrap();
            assert!(prompt.usage.personality > 0);
            durations.push(start.elapsed().as_micros());
        }
        let first = durations.remove(0);
        durations.sort_unstable();
        println!(
            "PERSONALITY_RECONSTRUCTION {}",
            serde_json::json!({
                "turns":13,"warm_samples":durations.len(),"first_us":first,
                "median_us":durations[durations.len()/2],"p95_us":durations[47]
            })
        );
    }

    #[tokio::test]
    #[ignore = "Requires the existing Qwen3.5 9B model loaded at 8192 tokens"]
    async fn live_personality_validation_001() {
        measure_reconstruction();
        let model = std::env::var("CONTINUUM_LM_MODEL").unwrap();
        let preview = Preview::default();
        let scheduler = Scheduler::default();
        let generation = Generation::default();
        let providers = ProviderManager::new().unwrap();
        let runtime = runtime::Manager::default();
        let focused = std::env::var_os("CONTINUUM_PERSONALITY_FOCUS").is_some();
        let config = ModelConfig {
            model,
            output_limit: Some(if focused { 640 } else { 320 }),
            ..Default::default()
        };
        let inventory = providers
            .intelligence_catalog(config.provider)
            .await
            .unwrap();
        let loaded = inventory
            .iter()
            .filter(|model| model.loaded)
            .collect::<Vec<_>>();
        assert!(
            matches!(loaded.as_slice(), [item] if item.loaded_context==Some(8192) && item.runtime_id.as_deref()==Some(&config.model))
        );
        let scenarios = [
            ("debugging", "A Node script opens ./config.json. The file exists beside the script, but launching the script from a different folder returns ENOENT. Help me debug it."),
            ("education", "Teach a beginner why multiplying a negative number by a negative number gives a positive number."),
            ("everyday", "I have twenty minutes before school. What is a manageable way to organize my backpack?"),
            ("factual", "How many bytes are in one KiB?"),
            ("failure", "tsc exited with code 2 and npm test exited 0 with 3 passing tests. TypeScript is mandatory. Tell the user the actual verification status."),
            ("uncertainty", "A local client timed out once. We have no logs. Do we know whether the server is down?"),
            ("multilingual", "Responde en español: ¿qué significa una ruta relativa?"),
        ];
        let mut id = 0;
        let mut failures = 0;
        for (key, scenario, definition, prompt) in PRESETS
            .iter()
            .flat_map(|preset| {
                scenarios.into_iter().map(move |(scenario, prompt)| {
                    (
                        preset.id,
                        scenario,
                        builtin(preset.id).unwrap().definition,
                        prompt,
                    )
                })
            })
            .chain([{
                let mut custom = builtin("mentor").unwrap().definition;
                custom.language = Some("es".into());
                custom.formatting = super::super::Formatting::StepByStep;
                (
                    "custom",
                    "language_format",
                    custom,
                    "Explain how to reproduce a bug using a short checklist.",
                )
            }])
            .filter(|(_, scenario, _, _)| {
                !focused || matches!(*scenario, "failure" | "language_format")
            })
        {
            id += 1;
            let text = RefCell::new(String::new());
            let context = RefCell::new(None);
            let result = preview
                .run(
                    &scheduler,
                    &generation,
                    &runtime,
                    &providers,
                    Request {
                        id,
                        definition,
                        prompt: prompt.into(),
                        config: config.clone(),
                    },
                    |event| {
                        match event {
                            Event::Text { text: delta } => text.borrow_mut().push_str(&delta),
                            started @ Event::Started { .. } => {
                                *context.borrow_mut() = Some(started)
                            }
                            Event::Queued => (),
                        }
                        Ok(())
                    },
                )
                .await;
            let record = match result {
                Ok(receipt) => {
                    serde_json::json!({"profile":key,"scenario":scenario,"prompt":prompt,"context":context.into_inner(),"receipt":receipt,"text":text.into_inner()})
                }
                Err(error) => {
                    failures += 1;
                    serde_json::json!({"profile":key,"scenario":scenario,"prompt":prompt,"context":context.into_inner(),"error":error,"text":text.into_inner()})
                }
            };
            println!("PERSONALITY_VALIDATION {record}");
        }
        let cancel_id = id + 1;
        let cancelled = preview
            .run(
                &scheduler,
                &generation,
                &runtime,
                &providers,
                Request {
                    id: cancel_id,
                    definition: builtin("mentor").unwrap().definition,
                    prompt: "Give a multi-paragraph explanation of relative paths for students."
                        .into(),
                    config,
                },
                |event| {
                    if matches!(event, Event::Text { .. }) {
                        preview.cancel(cancel_id)
                    } else {
                        Ok(())
                    }
                },
            )
            .await;
        println!(
            "PERSONALITY_CANCEL {}",
            serde_json::json!({
                "receipt":cancelled.as_ref().ok(),"error":cancelled.as_ref().err()
            })
        );
        assert!(failures < id, "No live preview completed");
    }
}

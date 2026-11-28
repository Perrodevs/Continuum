use crate::{
    context::{self, Usage},
    db::{sql, Database, Result},
    provider::{Frame, ModelConfig, PromptMessage, ProviderManager, ReportedUsage, StreamSignal},
};
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use std::{sync::Mutex, time::Duration};
use tokio_util::sync::CancellationToken;

#[derive(Serialize)]
pub struct Conversation {
    id: i64,
    title: String,
    mode: String,
    workspace_id: Option<i64>,
    system_prompt: String,
}

#[derive(Serialize)]
pub struct Message {
    id: i64,
    role: String,
    content: String,
    status: String,
    model: Option<String>,
    provider: Option<String>,
    created_at: String,
    reply_to: Option<i64>,
    diagnostic: Option<String>,
}

pub fn conversations(db: &Database) -> Result<Vec<Conversation>> {
    let connection = db.lock()?;
    let mut query = connection
        .prepare(
            "SELECT id,title,mode,workspace_id,system_prompt FROM conversations ORDER BY id DESC",
        )
        .map_err(sql)?;
    let rows = query
        .query_map([], |r| {
            Ok(Conversation {
                id: r.get(0)?,
                title: r.get(1)?,
                mode: r.get(2)?,
                workspace_id: r.get(3)?,
                system_prompt: r.get(4)?,
            })
        })
        .map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

pub fn create(db: &Database, mode: &str, workspace: Option<i64>) -> Result<i64> {
    if !matches!(mode, "chat" | "agent") {
        return Err("Invalid conversation mode.".into());
    }
    let connection = db.lock()?;
    if let Some(scope) = workspace.filter(|_| mode == "chat") {
        let approved: bool = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM permissions WHERE workspace_id=?1 AND read_enabled=1)",
                [scope],
                |row| row.get(0),
            )
            .map_err(sql)?;
        if !approved {
            return Err("Approve workspace read access before starting a project Chat.".into());
        }
    }
    connection
        .execute(
            "INSERT INTO conversations(title,mode,workspace_id) VALUES(?1,?2,?3)",
            params![
                if mode == "chat" {
                    "New conversation"
                } else {
                    "New planning session"
                },
                mode,
                workspace
            ],
        )
        .map_err(sql)?;
    Ok(connection.last_insert_rowid())
}

pub fn messages(db: &Database, id: i64) -> Result<Vec<Message>> {
    let connection = db.lock()?;
    let mut query = connection.prepare("SELECT id,role,content,status,model,provider,created_at,reply_to,diagnostic FROM messages WHERE conversation_id=?1 ORDER BY id").map_err(sql)?;
    let rows = query
        .query_map([id], |r| {
            Ok(Message {
                id: r.get(0)?,
                role: r.get(1)?,
                content: r.get(2)?,
                status: r.get(3)?,
                model: r.get(4)?,
                provider: r.get(5)?,
                created_at: r.get(6)?,
                reply_to: r.get(7)?,
                diagnostic: r.get(8)?,
            })
        })
        .map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

pub fn edit(db: &Database, id: i64, title: &str, system: &str) -> Result<()> {
    let title = title.trim();
    if title.is_empty() || title.chars().count() > 120 || system.len() > 24_000 {
        return Err(
            "Use a title up to 120 characters and a system prompt up to 24,000 bytes.".into(),
        );
    }
    if db
        .lock()?
        .execute(
            "UPDATE conversations SET title=?1,system_prompt=?2 WHERE id=?3",
            params![title, system, id],
        )
        .map_err(sql)?
        != 1
    {
        return Err("Conversation not found.".into());
    }
    Ok(())
}

pub fn delete(db: &Database, id: i64) -> Result<()> {
    db.lock()?.execute("DELETE FROM conversations WHERE id=?1 AND NOT EXISTS (SELECT 1 FROM messages WHERE conversation_id=?1 AND status='streaming')",[id]).map_err(sql)
        .and_then(|changed| if changed == 1 { Ok(()) } else { Err("Conversation is missing or active.".into()) })
}

#[derive(Default)]
pub struct Generation(Mutex<Option<(i64, CancellationToken)>>);

pub(crate) struct Active<'a>(&'a Generation);

impl Drop for Active<'_> {
    fn drop(&mut self) {
        if let Ok(mut current) = self.0 .0.lock() {
            *current = None;
        }
    }
}

impl Generation {
    pub(crate) fn start(&self, id: i64) -> Result<(Active<'_>, CancellationToken)> {
        let mut generation = self.0.lock().map_err(|_| "Generation lock failed.")?;
        if generation.is_some() {
            return Err("A generation is already running.".into());
        }
        let token = CancellationToken::new();
        *generation = Some((id, token.clone()));
        Ok((Active(self), token))
    }

    pub fn when_idle<T>(&self, operation: impl FnOnce() -> Result<T>) -> Result<T> {
        let active = self.0.lock().map_err(|_| "Generation lock failed.")?;
        if active.is_some() {
            return Err("Stop the active generation first.".into());
        }
        operation()
    }

    pub fn stop(&self, id: i64) -> Result<()> {
        if let Some((active, token)) = &*self.0.lock().map_err(|_| "Generation lock failed.")? {
            if *active == id {
                token.cancel();
            }
        }
        Ok(())
    }

    pub(crate) fn remote_chat(&self, db: &Database, stop: bool) -> Result<bool> {
        let running = self.0.lock().map_err(|_| "Generation lock failed.")?;
        let Some((id, cancel)) = running.as_ref().filter(|(_, token)| !token.is_cancelled()) else {
            return Ok(false);
        };
        let mut connection = db.lock()?;
        let is_chat = connection
            .query_row(
                "SELECT mode='chat' FROM conversations WHERE id=?1",
                [id],
                |row| row.get::<_, bool>(0),
            )
            .optional()
            .map_err(sql)?
            == Some(true);
        if is_chat && stop {
            let transaction = connection.transaction().map_err(sql)?;
            let operation = crate::journal::pending(
                &transaction,
                None,
                None,
                "telegram.stop_chat_requested",
                "paired account and local opt-in",
            )?;
            crate::journal::start(&transaction, &operation)?;
            crate::journal::finish(&transaction, &operation, "completed", false, None)?;
            transaction.commit().map_err(sql)?;
            cancel.cancel();
        }
        Ok(is_chat)
    }
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Preparing,
    Started {
        assistant_id: i64,
        usage: Usage,
    },
    Text {
        assistant_id: i64,
        text: String,
    },
    Memory {
        notice: crate::automatic_memory::Notice,
    },
}

struct Prepared {
    assistant_id: i64,
    prompt: Vec<PromptMessage>,
    usage: Usage,
    operation: String,
    user: i64,
    memory_notice: Option<crate::automatic_memory::Notice>,
}

#[cfg(test)]
fn prepare(
    db: &Database,
    conversation: i64,
    input: Option<String>,
    config: &ModelConfig,
) -> Result<Prepared> {
    prepare_with_memory(
        db,
        conversation,
        input,
        config,
        &Default::default(),
        &Default::default(),
    )
}

pub(crate) fn insert_user(
    db: &rusqlite::Connection,
    conversation: i64,
    input: &str,
) -> Result<i64> {
    let input = input.trim();
    if input.is_empty() || input.len() > 256_000 {
        return Err("Enter a message up to 256,000 bytes.".into());
    }
    db.execute(
        "INSERT INTO messages(conversation_id,role,content,status) VALUES(?1,'user',?2,'complete')",
        params![conversation, input],
    )
    .map_err(sql)?;
    let user = db.last_insert_rowid();
    if !crate::automatic_memory::sensitive(input) {
        let title: String = input
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(52)
            .collect();
        db.execute("UPDATE conversations SET title=?1 WHERE id=?2 AND title IN ('New conversation','New planning session') AND
          (SELECT count(*) FROM messages WHERE conversation_id=?2)=1",params![title,conversation]).map_err(sql)?;
    }
    Ok(user)
}

pub(crate) fn require_project_chat_read(
    db: &rusqlite::Connection,
    conversation: i64,
) -> Result<()> {
    let blocked: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM conversations c
        WHERE c.id=?1 AND c.mode='chat' AND c.workspace_id IS NOT NULL AND NOT EXISTS(
            SELECT 1 FROM permissions p WHERE p.workspace_id=c.workspace_id AND p.read_enabled=1))",
            [conversation],
            |row| row.get(0),
        )
        .map_err(sql)?;
    if blocked {
        return Err("Workspace read access is required for this project Chat.".into());
    }
    Ok(())
}

fn prepare_with_memory(
    db: &Database,
    conversation: i64,
    input: Option<String>,
    config: &ModelConfig,
    semantic: &crate::semantic::Selection,
    counter: &crate::tokenizer::Counter,
) -> Result<Prepared> {
    crate::provider::validate_config(config)?;
    if config.model.trim().is_empty() {
        return Err("Select a model and a valid context limit.".into());
    }
    let mut connection = db.lock()?;
    require_project_chat_read(&connection, conversation)?;
    let mut transaction = connection.transaction().map_err(sql)?;
    let (user, memory_notice) = match input {
        Some(input) => {
            let user = insert_user(&transaction, conversation, &input)?;
            let notice = crate::automatic_memory::automatic(&mut transaction, conversation, user, input.trim())?;
            (user, notice)
        }
        None => (transaction.query_row("SELECT id FROM messages WHERE conversation_id=?1 AND role='user' ORDER BY id DESC LIMIT 1",
            [conversation], |r| r.get(0)).optional().map_err(sql)?.ok_or("Send a message before regenerating.")?, None),
    };
    let prompt = context::reconstruct_counted(
        &transaction,
        conversation,
        user,
        config.context_limit,
        config.output_limit,
        semantic,
        counter,
    )?;
    transaction.execute("INSERT INTO messages(conversation_id,role,content,status,model,provider,reply_to) VALUES(?1,'assistant','','streaming',?2,?3,?4)",
        params![conversation,config.model,config.provider.id(),user]).map_err(sql)?;
    let assistant_id = transaction.last_insert_rowid();
    let encoded =
        serde_json::to_string(&prompt.usage).map_err(|_| "Cannot encode context usage.")?;
    let refs = serde_json::to_string(&prompt.memory_refs)
        .map_err(|_| "Cannot encode context memory references.")?;
    transaction.execute("INSERT INTO context_runs(message_id,usage,memory_refs,compaction_id) VALUES(?1,?2,?3,?4)",
        params![assistant_id,encoded,refs,prompt.compaction]).map_err(sql)?;
    if prompt.new_compaction {
        crate::continuity::checkpoint(
            &transaction,
            Some(conversation),
            Some(assistant_id),
            "Context compaction saved",
            "compaction",
        )?;
    } else if transaction
        .query_row(
            "SELECT workspace_id IS NOT NULL FROM conversations WHERE id=?1",
            [conversation],
            |r| r.get::<_, bool>(0),
        )
        .map_err(sql)?
    {
        crate::continuity::checkpoint(
            &transaction,
            Some(conversation),
            Some(assistant_id),
            "Generation baseline",
            "started",
        )?;
    }
    let operation = crate::journal::pending(
        &transaction,
        None,
        Some(conversation),
        "chat.generate",
        "not_applicable",
    )?;
    crate::journal::start(&transaction, &operation)?;
    transaction
        .execute(
            "UPDATE operation_journal SET message_id=?1 WHERE id=?2",
            params![assistant_id, operation],
        )
        .map_err(sql)?;
    transaction.commit().map_err(sql)?;
    Ok(Prepared {
        assistant_id,
        prompt: prompt.messages,
        usage: prompt.usage,
        operation,
        user,
        memory_notice,
    })
}

pub async fn generate(
    db: &Database,
    manager: &ProviderManager,
    generation: &Generation,
    emit: impl Fn(Event) -> Result<()>,
    conversation: i64,
    input: Option<String>,
    mut config: ModelConfig,
) -> Result<String> {
    let (_active, cancellation) = generation.start(conversation)?;
    if let Some((text, command)) = input
        .as_deref()
        .and_then(|text| crate::automatic_memory::command(text).map(|command| (text, command)))
    {
        let notice = crate::automatic_memory::explicit_turn(db, conversation, text, command)?;
        // Detachment cannot roll back committed memory or the authoritative reply.
        let _ = emit(Event::Memory { notice });
        return Ok("memory_handled".into());
    }
    if input.is_none() {
        let previous: Option<String> = db.lock()?.query_row(
            "SELECT content FROM messages WHERE conversation_id=?1 AND role='user' ORDER BY id DESC LIMIT 1",
            [conversation], |row| row.get(0),
        ).optional().map_err(sql)?;
        if previous
            .as_deref()
            .is_some_and(|text| crate::automatic_memory::command(text).is_some())
        {
            return Err("Memory requests do not replay on regeneration. Send a new instruction to change memory.".into());
        }
    }
    emit(Event::Preparing)?;
    let (metadata, semantic) = tokio::select! {
        biased;
        _ = cancellation.cancelled() => return Ok("cancelled".into()),
        prepared = async {
            let metadata = manager.metadata(&config).await.ok();
            let semantic = crate::semantic::rank(db, manager, conversation, input.as_deref()).await;
            (metadata, semantic)
        } => prepared,
    };
    if cancellation.is_cancelled() {
        return Ok("cancelled".into());
    }
    if let Some(metadata) = &metadata {
        config.context_limit = [
            Some(config.context_limit),
            metadata.loaded_context,
            metadata.maximum,
        ]
        .into_iter()
        .flatten()
        .min()
        .expect("configured limit is present");
    }
    let reasoning_off = metadata.as_ref().is_some_and(|model| model.reasoning_off);
    let counter = manager
        .tokenizers
        .checked(&config, metadata.and_then(|m| m.vocabulary_size));
    let Prepared {
        assistant_id,
        prompt,
        usage,
        operation,
        user,
        memory_notice,
    } = prepare_with_memory(
        db,
        conversation,
        input.clone(),
        &config,
        &semantic,
        &counter,
    )?;
    let suggest = memory_notice.is_none();
    if let Some(notice) = memory_notice {
        let _ = emit(Event::Memory { notice });
    }
    let mut output = StreamOutput::default();
    let result = if emit(Event::Started {
        assistant_id,
        usage,
    })
    .is_err()
    {
        Err("The chat window disconnected.".into())
    } else {
        tokio::select! {
            biased;
            _ = cancellation.cancelled() => Ok("cancelled"),
            result = stream(db,manager,&config,&emit,assistant_id,(&prompt, reasoning_off),&mut output) => result,
        }
    };
    let result = if cancellation.is_cancelled() {
        Ok("cancelled")
    } else {
        result
    };
    let status = result.as_deref().unwrap_or("failed");
    {
        let mut connection = db.lock()?;
        let transaction = connection.transaction().map_err(sql)?;
        transaction
            .execute(
                "UPDATE messages SET status=?1,content=?2,diagnostic=?4 WHERE id=?3",
                params![status, output.text, assistant_id, result.as_ref().err()],
            )
            .map_err(sql)?;
        transaction.execute("UPDATE context_runs SET input_tokens=?1,output_tokens=?2,estimated_output=?3 WHERE message_id=?4",
        params![output.reported.input,output.reported.output,output.text.len().div_ceil(3),assistant_id]).map_err(sql)?;
        let checkpoint = crate::continuity::checkpoint(
            &transaction,
            Some(conversation),
            Some(assistant_id),
            &format!("Generation {status}"),
            status,
        )?;
        crate::journal::finish(
            &transaction,
            &operation,
            if status == "complete" {
                "completed"
            } else {
                status
            },
            status == "complete",
            Some(checkpoint),
        )?;
        transaction.commit().map_err(sql)?;
    }
    if suggest && status == "complete" && !cancellation.is_cancelled() {
        if let Some(text) = input.as_deref() {
            match crate::automatic_memory::suggest(
                db,
                manager,
                &config,
                &cancellation,
                conversation,
                user,
                text,
            )
            .await
            {
                Ok(Some(notice)) => {
                    let _ = emit(Event::Memory { notice });
                }
                Ok(None) => {}
                Err(_) => {
                    let _ = emit(Event::Memory {
                        notice: crate::automatic_memory::Notice::failure(),
                    });
                }
            }
        }
    }
    result.map(str::to_owned)
}

#[derive(Default)]
pub(crate) struct StreamOutput {
    text: String,
    pub(crate) reported: ReportedUsage,
    reasoning: bool,
    tools: bool,
    length: bool,
    filtered: bool,
}

impl StreamOutput {
    fn completion(&self) -> Result<&'static str> {
        if self.filtered {
            return Err("The provider filtered this completion.".into());
        }
        if self.length {
            let message = if !self.text.trim().is_empty() {
                "The model reached its output limit. The answer is incomplete."
            } else if self.reasoning || self.reported.reasoning.is_some_and(|tokens| tokens > 0) {
                "The model sent reasoning and reached its output limit before answering. Reduce reasoning in your model server or raise the output limit in Models."
            } else {
                "The model reached its output limit before sending an answer. Increase the output limit or choose another model."
            };
            return Err(message.into());
        }
        if !self.text.trim().is_empty() {
            return Ok("complete");
        }
        Err(if self.tools {
            "The provider returned tool calls without an answer. Chat does not execute tools."
        } else if self.reasoning {
            "The model returned reasoning without a visible answer. Try another model or adjust its reasoning settings."
        } else {
            "The provider finished without sending an answer. Try regenerating or checking the model server."
        }.into())
    }
}

async fn stream(
    db: &Database,
    manager: &ProviderManager,
    config: &ModelConfig,
    emit: &impl Fn(Event) -> Result<()>,
    id: i64,
    request: (&[PromptMessage], bool),
    output: &mut StreamOutput,
) -> Result<&'static str> {
    let mut last_saved = std::time::Instant::now();
    response_stream(
        manager,
        config,
        request,
        output,
        2_000_000,
        |text, delta| {
            if last_saved.elapsed() >= Duration::from_millis(250) {
                db.lock()?
                    .execute(
                        "UPDATE messages SET content=?1 WHERE id=?2",
                        params![text, id],
                    )
                    .map_err(sql)?;
                last_saved = std::time::Instant::now();
            }
            emit(Event::Text {
                assistant_id: id,
                text: delta,
            })
        },
    )
    .await
}

pub(crate) async fn response_stream(
    manager: &ProviderManager,
    config: &ModelConfig,
    request: (&[PromptMessage], bool),
    output: &mut StreamOutput,
    byte_limit: usize,
    mut on_text: impl FnMut(&str, String) -> Result<()>,
) -> Result<&'static str> {
    let (mut response, mut decoder) = manager.stream(config, request.0, request.1).await?;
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
                Frame::Text(delta) => {
                    if output.text.len() + delta.len() > byte_limit {
                        return Err("Provider response exceeded the application limit.".into());
                    }
                    output.text.push_str(&delta);
                    on_text(&output.text, delta)?;
                }
                Frame::FinishReason(_) => (),
                Frame::Usage(usage) => output.reported = usage,
                Frame::Done(usage) => {
                    if usage.input.is_some() || usage.output.is_some() {
                        output.reported = usage;
                    }
                    return output.completion();
                }
                Frame::Signal(signal) => match signal {
                    StreamSignal::Reasoning => output.reasoning = true,
                    StreamSignal::Tools => output.tools = true,
                    StreamSignal::Length => output.length = true,
                    StreamSignal::Filtered => output.filtered = true,
                },
            }
        }
        if chunk.is_none() {
            break;
        }
    }
    Err("Provider stream ended before its completion marker.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_invisible_and_incomplete_answers_without_inventing_text() {
        let mut output = StreamOutput::default();
        assert!(output
            .completion()
            .unwrap_err()
            .contains("without sending an answer"));
        output.reasoning = true;
        assert!(output
            .completion()
            .unwrap_err()
            .contains("reasoning without"));
        output.tools = true;
        assert!(output.completion().unwrap_err().contains("tool calls"));
        output.length = true;
        assert!(output.completion().unwrap_err().contains("sent reasoning"));
        output.reasoning = false;
        assert!(output.completion().unwrap_err().contains("before sending"));
        output.reported.reasoning = Some(64);
        assert!(output.completion().unwrap_err().contains("sent reasoning"));
        output.text = "Partial".into();
        assert!(output
            .completion()
            .unwrap_err()
            .contains("answer is incomplete"));
        output.length = false;
        assert_eq!(output.completion().unwrap(), "complete");
    }

    #[test]
    fn telegram_can_request_chat_cancellation_but_cannot_touch_agent_generation() {
        let db = Database::open(std::path::Path::new(":memory:")).unwrap();
        let generation = Generation::default();
        let agent = create(&db, "agent", None).unwrap();
        let (active, cancellation) = generation.start(agent).unwrap();
        assert!(!generation.remote_chat(&db, true).unwrap());
        assert!(!cancellation.is_cancelled());
        drop(active);

        let chat = create(&db, "chat", None).unwrap();
        let (_active, cancellation) = generation.start(chat).unwrap();
        assert!(generation.remote_chat(&db, false).unwrap());
        assert!(!cancellation.is_cancelled());
        assert!(generation.remote_chat(&db, true).unwrap());
        assert!(cancellation.is_cancelled());
        assert!(!generation.remote_chat(&db, true).unwrap());
        let count: usize = db.lock().unwrap().query_row(
            "SELECT count(*) FROM operation_journal WHERE operation='telegram.stop_chat_requested' AND session_id IS NULL AND state='completed'",
            [],
            |row| row.get(0),
        ).unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn restarted_chat_injects_only_current_memory_and_respects_workspace_revocation() {
        let fixture = tempfile::tempdir().unwrap();
        let db_path = fixture.path().join("recall.sqlite3");
        let first_dir = tempfile::tempdir().unwrap();
        let second_dir = tempfile::tempdir().unwrap();
        let db = Database::open(&db_path).unwrap();
        let first = crate::workspace::register(&db, first_dir.path().to_str().unwrap()).unwrap();
        let second = crate::workspace::register(&db, second_dir.path().to_str().unwrap()).unwrap();
        crate::workspace::grant(&db, first, true).unwrap();
        crate::workspace::grant(&db, second, true).unwrap();
        crate::automatic_memory::set_enabled(&db, true).unwrap();
        let config = ModelConfig {
            model: "fixture-model".into(),
            ..ModelConfig::default()
        };
        let facts = [
            (
                None,
                "I am the creator of fictional Larkstone.",
                "Larkstone",
            ),
            (Some(first), "Our project uses Ironquay.", "Ironquay"),
            (Some(second), "Our project uses Flintmere.", "Flintmere"),
        ];
        for (workspace, fact, _) in facts {
            let conversation = create(&db, "chat", workspace).unwrap();
            prepare(&db, conversation, Some(fact.into()), &config).unwrap();
        }
        drop(db);

        let db = Database::open(&db_path).unwrap();
        let mut first_chat = None;
        for (scope, _, own_fact) in facts {
            let conversation = create(&db, "chat", scope).unwrap();
            let prepared = prepare(
                &db,
                conversation,
                Some("Review Larkstone, Ironquay, and Flintmere.".into()),
                &config,
            )
            .unwrap();
            let reference_text = prepared
                .prompt
                .iter()
                .filter(|message| message.role == "system")
                .map(|message| message.content.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            for (_, _, fact) in facts {
                assert_eq!(reference_text.contains(fact), fact == own_fact, "{fact}");
            }
            if scope == Some(first) {
                first_chat = Some(conversation);
            }
        }

        {
            let conn = db.lock().unwrap();
            for (_, fact, _) in facts {
                assert!(crate::memory::validate_external_arguments(
                    &conn,
                    &serde_json::json!({ "description": fact }),
                )
                .is_err());
            }
            assert!(crate::memory::validate_external_arguments(
                &conn,
                &serde_json::json!({ "description": "Review the fictional sample." }),
            )
            .is_ok());
        }

        crate::workspace::grant(&db, first, false).unwrap();
        let first_chat = first_chat.unwrap();
        let saved_messages = messages(&db, first_chat).unwrap().len();
        assert!(prepare(&db, first_chat, Some("Recall Ironquay.".into()), &config).is_err());
        assert_eq!(messages(&db, first_chat).unwrap().len(), saved_messages);
    }

    #[test]
    fn regenerate_keeps_original_responses_and_uses_latest_successful_reply() {
        let db = Database::open(std::path::Path::new(":memory:")).unwrap();
        let id = create(&db, "chat", None).unwrap();
        let config = ModelConfig {
            model: "test".into(),
            ..ModelConfig::default()
        };
        let first = prepare(&db, id, Some("first".into()), &config).unwrap();
        db.lock()
            .unwrap()
            .execute(
                "UPDATE messages SET content='original',status='complete' WHERE id=?1",
                [first.assistant_id],
            )
            .unwrap();
        let second = prepare(&db, id, None, &config).unwrap();
        assert_eq!(
            second.prompt.iter().filter(|m| m.role != "system").count(),
            1
        );
        db.lock()
            .unwrap()
            .execute(
                "UPDATE messages SET content='latest',status='complete' WHERE id=?1",
                [second.assistant_id],
            )
            .unwrap();
        let next = prepare(&db, id, Some("next".into()), &config).unwrap();
        assert_eq!(
            next.prompt
                .iter()
                .filter(|m| m.role != "system")
                .map(|m| m.content.as_str())
                .collect::<Vec<_>>(),
            ["first", "latest", "next"]
        );
        assert_eq!(messages(&db, id).unwrap().len(), 5);
    }
    #[test]
    fn failed_compaction_keeps_original_turns_and_uses_a_bounded_fallback() {
        let db = Database::open(std::path::Path::new(":memory:")).unwrap();
        let session = create(&db, "chat", None).unwrap();
        let config = ModelConfig {
            model: "test".into(),
            context_limit: 1024,
            ..ModelConfig::default()
        };
        prepare(&db, session, Some("An objective.".into()), &config).unwrap();
        {
            let db = db.lock().unwrap();
            db.execute("INSERT INTO messages(conversation_id,role,content,status) VALUES(?1,'user',?2,'complete')",
                params![session,"architecture ".repeat(500)]).unwrap();
        }
        prepare(&db, session, Some("Please continue.".into()), &config).unwrap();
        let count = messages(&db, session).unwrap().len();
        {
            let db = db.lock().unwrap();
            assert!(crate::compaction::list(&db, session).unwrap()[0]
                .summary
                .is_some());
            db.execute_batch(
                "CREATE TRIGGER trigger_compaction_failure BEFORE INSERT ON compactions
                BEGIN SELECT RAISE(ABORT, 'test failure'); END;",
            )
            .unwrap();
            // Advance the history boundary so this request must write a new version.
            db.execute("INSERT INTO messages(conversation_id,role,content,status) VALUES(?1,'user',?2,'complete')",
                params![session,"long requirements ".repeat(500)]).unwrap();
        }
        let response = prepare(&db, session, Some("Next?".into()), &config).unwrap();
        assert_eq!(response.usage.stage, "fallback");
        assert_eq!(messages(&db, session).unwrap().len(), count + 3);
        assert!(
            crate::compaction::list(&db.lock().unwrap(), session).unwrap()[0]
                .summary
                .is_some()
        );
    }

    #[tokio::test]
    async fn cancel_during_preparation_leaves_no_partial_turn_or_journal() {
        let db = Database::open(std::path::Path::new(":memory:")).unwrap();
        let manager = ProviderManager::new().unwrap();
        let generation = Generation::default();
        let id = create(&db, "chat", None).unwrap();
        let status = generate(
            &db,
            &manager,
            &generation,
            |event| {
                assert!(matches!(event, Event::Preparing));
                generation.stop(id)
            },
            id,
            Some("Fictional unsent draft".into()),
            ModelConfig {
                model: "synthetic".into(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(status, "cancelled");
        assert!(messages(&db, id).unwrap().is_empty());
        assert_eq!(
            db.lock()
                .unwrap()
                .query_row("SELECT COUNT(*) FROM operation_journal", [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
        generation.when_idle(|| Ok(())).unwrap();
    }

    #[tokio::test]
    #[ignore = "requires local LM Studio and Qwen"]
    async fn live_repeated_qwen_chat() {
        let db = Database::open(std::path::Path::new(":memory:")).unwrap();
        let config = ModelConfig {
            model: std::env::var("CONTINUUM_LM_MODEL").unwrap(),
            ..Default::default()
        };
        let manager = ProviderManager::new().unwrap();
        let generation = Generation::default();
        assert!(manager.metadata(&config).await.unwrap().reasoning_off);
        let id = create(&db, "chat", None).unwrap();
        for (index, output_limit) in [None, Some(4096), None, Some(4096), None]
            .into_iter()
            .enumerate()
        {
            let attempt = index + 1;
            let config = ModelConfig {
                output_limit,
                ..config.clone()
            };
            let budget = crate::provider::output_budget(config.context_limit, config.output_limit);
            let start = std::time::Instant::now();
            let first = std::cell::Cell::new(None);
            let status = generate(
                &db,
                &manager,
                &generation,
                |event| {
                    if matches!(event, Event::Text { .. }) && first.get().is_none() {
                        first.set(Some(start.elapsed()));
                    }
                    Ok(())
                },
                id,
                Some(format!(
                    "For request {attempt}, reply with exactly OK and no other text."
                )),
                config,
            )
            .await
            .unwrap();
            let last = messages(&db, id).unwrap().pop().unwrap();
            assert_eq!(status, "complete");
            assert_eq!(last.content.trim(), "OK");
            assert!(last.diagnostic.is_none());
            let (input, output): (Option<i64>, Option<i64>) = db
                .lock()
                .unwrap()
                .query_row(
                    "SELECT input_tokens, output_tokens FROM context_runs WHERE message_id=?1",
                    [last.id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .unwrap();
            eprintln!(
                "Qwen Chat request {attempt}: budget {budget}, reported input {input:?}, output {output:?}, first text {:?}, total {:?}",
                first.get().expect("successful response must stream text"),
                start.elapsed()
            );
        }
    }

    #[tokio::test]
    #[ignore = "requires at least one configured real local provider"]
    async fn live_local_providers_stream_cancel_and_reopen() {
        use crate::{checkpoints, provider::ProviderKind};
        use std::cell::RefCell;

        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("live.sqlite3");
        let mut db = Database::open(&path).unwrap();
        let project = directory.path().join("project");
        std::fs::create_dir(&project).unwrap();
        std::fs::write(project.join("requirements.txt"), "SQLite is required.").unwrap();
        let scope = crate::workspace::register(&db, project.to_str().unwrap()).unwrap();
        crate::workspace::grant(&db, scope, true).unwrap();
        let session = create(&db, "agent", Some(scope)).unwrap();
        crate::memory::save(&db, Some(scope), None, "SQLite is required.", true).unwrap();
        crate::save_setting(&db, "include_pins", "true").unwrap();
        crate::continuity::set_task(&db, session, None, "Record requirements", true).unwrap();
        crate::continuity::set_task(&db, session, None, "Implement storage", false).unwrap();
        crate::continuity::track(&db, session, vec!["requirements.txt".into()]).unwrap();
        let mut manager = ProviderManager::new().unwrap();
        manager.use_local_tokenizers(directory.path().join("tokenizers"));
        let generation = Generation::default();

        if let Ok(embedding) = std::env::var("CONTINUUM_EMBED_MODEL") {
            let vectors = manager
                .embeddings(
                    &embedding,
                    &["sqlite durability".into(), "persistent storage".into()],
                )
                .await
                .unwrap();
            assert_eq!(vectors.len(), 2);
            assert_eq!(vectors[0].len(), vectors[1].len());
            assert!(!vectors[0].is_empty());
            eprintln!("Verified real LM Studio embedding batch");
        }
        let mut tested = 0;
        let mut expected_messages = 0;
        for (provider, variable) in [
            (ProviderKind::LmStudio, "CONTINUUM_LM_MODEL"),
            (ProviderKind::Ollama, "CONTINUUM_OLLAMA_MODEL"),
            (ProviderKind::Compatible, "CONTINUUM_OLLAMA_MODEL"),
        ] {
            let Ok(model) = std::env::var(variable) else {
                continue;
            };
            tested += 1;
            expected_messages += 2;
            let endpoint = (provider == ProviderKind::Compatible)
                .then(|| "http://127.0.0.1:11434/v1".to_string());
            assert!(manager
                .models(provider, endpoint.as_deref())
                .await
                .unwrap()
                .contains(&model));
            let config = ModelConfig {
                provider,
                model,
                context_limit: 8192,
                endpoint,
                output_limit: (provider == ProviderKind::LmStudio).then_some(4096),
            };
            crate::persist_model(&db, &config, Some(session)).unwrap();
            let metadata = manager.metadata(&config).await.unwrap();
            if provider != ProviderKind::Compatible {
                assert!(metadata.maximum.is_some());
            }
            let tokenizer_fixture = match provider {
                ProviderKind::LmStudio => std::env::var_os("CONTINUUM_QWEN_TOKENIZER"),
                ProviderKind::Ollama => std::env::var_os("CONTINUUM_SMOLLM_TOKENIZER"),
                _ => None,
            };
            if let Some(path) = &tokenizer_fixture {
                manager
                    .tokenizers
                    .import(
                        &config,
                        std::path::Path::new(path),
                        metadata.vocabulary_size,
                    )
                    .unwrap();
            }
            let received = RefCell::new(String::new());
            let start = std::time::Instant::now();
            let first = std::cell::Cell::new(None);
            let outcome = generate(
                &db,
                &manager,
                &generation,
                |event| {
                    if let Event::Text { text, .. } = event {
                        received.borrow_mut().push_str(&text);
                        if !text.trim().is_empty() && first.get().is_none() {
                            first.set(Some(start.elapsed()));
                        }
                    }
                    Ok(())
                },
                session,
                Some("Answer only OK. /no_think".into()),
                config.clone(),
            )
            .await;
            let response = messages(&db, session).unwrap().pop().unwrap();
            let expected_journal = match outcome.as_deref() {
                Ok("complete") => "completed",
                Err(error) if error.contains("answer is incomplete") => {
                    assert_eq!(response.status, "failed");
                    assert_eq!(response.diagnostic.as_deref(), Some(error.as_str()));
                    eprintln!(
                        "{} delivered visible text up to its output limit",
                        provider.id()
                    );
                    "failed"
                }
                other => panic!("{} unexpected generation result: {other:?}", provider.id()),
            };
            assert_eq!(response.content, received.into_inner());
            assert!(!response.content.trim().is_empty());
            {
                let db = db.lock().unwrap();
                let (input, output, included):(Option<i64>,Option<i64>,i64)=db.query_row(
                    "SELECT input_tokens,output_tokens,json_array_length(memory_refs) FROM context_runs WHERE message_id=?1",
                    [response.id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap();
                if provider != ProviderKind::Compatible {
                    assert!(input.is_some_and(|n| n > 0));
                    assert!(output.is_some_and(|n| n > 0));
                }
                let method: String = db
                    .query_row(
                        "SELECT usage->>'count_kind' FROM context_runs WHERE message_id=?1",
                        [response.id],
                        |r| r.get(0),
                    )
                    .unwrap();
                if tokenizer_fixture.is_some() {
                    assert_eq!(method, "model_specific");
                }
                assert_eq!(
                    db.query_row(
                        "SELECT state FROM operation_journal WHERE message_id=?1",
                        [response.id],
                        |r| r.get::<_, String>(0)
                    )
                    .unwrap(),
                    expected_journal
                );
                eprintln!(
                    "Verified {} pre-request count: {method}; provider input: {:?}",
                    provider.id(),
                    input
                );
                assert_eq!(included, 1);
            }
            if provider == ProviderKind::LmStudio {
                expected_messages += 2;
                let abandoned = prepare(
                    &db,
                    session,
                    Some("Resume gathering requirements.".into()),
                    &config,
                )
                .unwrap();
                drop(db);
                db = Database::open(&path).unwrap();
                let incident=db.lock().unwrap().query_row("SELECT id FROM checkpoints WHERE message_id=?1 AND label='Interrupted generation'",
                    [abandoned.assistant_id],|r|r.get::<_,i64>(0)).unwrap();
                assert_eq!(
                    crate::continuity::review(&db.lock().unwrap(), incident)
                        .unwrap()
                        .state,
                    "matches"
                );
                assert_eq!(
                    crate::continuity::restore(&db, incident, true).unwrap(),
                    session
                );
            }
            eprintln!(
                "Verified live {} streaming: first visible text {:?}, total {:?}",
                provider.id(),
                first.get().expect("visible text required"),
                start.elapsed()
            );

            if provider != ProviderKind::Compatible {
                expected_messages += 4;
                let cancelled_at = std::cell::Cell::new(None);
                let status = generate(
                    &db,
                    &manager,
                    &generation,
                    |event| {
                        if matches!(event, Event::Text { .. }) {
                            generation.stop(session)?;
                            cancelled_at.set(Some(std::time::Instant::now()));
                        }
                        Ok(())
                    },
                    session,
                    Some(
                        "Write a detailed story about building a garden, at least 600 words."
                            .into(),
                    ),
                    config.clone(),
                )
                .await
                .unwrap();
                assert_eq!(status, "cancelled");
                eprintln!(
                    "{} cancellation after text: {:?}",
                    provider.id(),
                    cancelled_at.get().unwrap().elapsed()
                );
                let response = messages(&db, session).unwrap().pop().unwrap();
                assert!(!response.content.trim().is_empty());
                assert_eq!(response.status, "cancelled");
                let missing = ModelConfig {
                    model: "continuum-nonexistent-smoke-model".into(),
                    ..config
                };
                assert!(generate(
                    &db,
                    &manager,
                    &generation,
                    |_| Ok(()),
                    session,
                    Some("Test failure.".into()),
                    missing
                )
                .await
                .is_err());
                assert_eq!(
                    messages(&db, session).unwrap().pop().unwrap().status,
                    "failed"
                );
            }
        }
        drop(db);
        let reopened = Database::open(&path).unwrap();
        assert!(tested > 0, "set a local test model ID");
        assert_eq!(
            messages(&reopened, session).unwrap().len(),
            expected_messages
        );
        assert!(checkpoints::list(&reopened).unwrap().len() >= expected_messages / 2);
        let db = reopened.lock().unwrap();
        assert_eq!(
            db.query_row(
                "SELECT count(*) FROM checkpoints WHERE label='Model switched'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            tested - 1
        );
        assert_eq!(crate::continuity::tasks(&db, session).unwrap().len(), 2);
        eprintln!("Verified history/checkpoints after reopen across {tested} configured adapters");
    }
}

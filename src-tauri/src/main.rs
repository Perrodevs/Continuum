#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agent;
mod agent_diff;
mod agent_git;
mod agent_tasks;
mod agent_tool_stream;
mod agent_workspace;
mod appearance;
mod backups;
mod benchmark;

mod automatic_memory;
mod chat;
mod checkpoints;
mod compaction;
mod context;
mod context_budget;
mod continuity;
mod db;
mod execution;
mod health;
mod integrity;
mod intelligence;
mod journal;
mod memory;
mod personality;
mod provider;
mod recovery;
mod semantic;
mod setup_inventory;
mod setup_preferences;
#[cfg(test)]
mod stress;
mod telegram;
mod tokenizer;
mod tools;
mod validation_profile;
mod verification;
mod visual_export;
mod voice;
mod workspace;

use db::{sql, Database, Result};
use fs2::FileExt;
use provider::{ModelConfig, ProviderKind, ProviderManager};
use rusqlite::{params, OptionalExtension};
use std::{
    fs::{File, OpenOptions},
    path::PathBuf,
};
use tauri::{ipc::Channel, Emitter, Manager, State};

struct AppState {
    db: Database,
    providers: ProviderManager,
    generation: chat::Generation,
    goals: intelligence::Scheduler,
    personality_preview: personality::preview::Preview,
    voice: voice::Manager,
    voice_download: setup_inventory::Manager,
    shutdown_state: std::sync::atomic::AtomicU8,
    sandbox: execution::sandbox::Manager,
    runtime: execution::runtime::Manager,
    tools: tools::Manager,
    telegram: telegram::Manager,
    data: PathBuf,
    _instance: File,
}

impl AppState {
    fn voice_services(&self) -> voice::Services<'_> {
        voice::Services {
            db: &self.db,
            data: &self.data,
            scheduler: &self.goals,
            generation: &self.generation,
            runtime: &self.runtime,
        }
    }
}

#[tauri::command]
fn setup_preferences(state: State<'_, AppState>) -> Result<setup_preferences::Experience> {
    setup_preferences::get(&state.db)
}

#[tauri::command]
fn setup_save(state: State<'_, AppState>, experience: setup_preferences::Experience) -> Result<()> {
    setup_preferences::save(&state.db, experience)
}

#[tauri::command]
async fn setup_inventory(state: State<'_, AppState>) -> Result<setup_inventory::Inventory> {
    Ok(setup_inventory::inventory(&state.providers, &state.data).await)
}

#[tauri::command]
async fn setup_install_voice(
    state: State<'_, AppState>,
    sha256: String,
    events: Channel<setup_inventory::Progress>,
) -> Result<()> {
    state
        .voice_download
        .install(&state.data, &sha256, |progress| {
            events
                .send(progress)
                .map_err(|_| "The download window disconnected.".into())
        })
        .await
}

#[tauri::command]
fn setup_cancel_voice(state: State<'_, AppState>) -> Result<bool> {
    state.voice_download.cancel()
}

#[tauri::command]
fn setup_remove_voice(state: State<'_, AppState>) -> Result<bool> {
    state
        .generation
        .when_idle(|| state.voice_download.remove(&state.data))
}

#[tauri::command]
fn appearance_settings(state: State<'_, AppState>) -> Result<appearance::Settings> {
    appearance::load(&state.db)
}

#[tauri::command]
fn save_appearance_settings(
    state: State<'_, AppState>,
    settings: appearance::Settings,
) -> Result<()> {
    appearance::save(&state.db, settings)
}

/// Send only lifecycle metadata. No text, arguments, device identifiers or audio
/// use this application-wide channel.
fn emit_presence(app: &tauri::AppHandle, source: &str, id: &str, session: i64, phase: &str) {
    let _ = app.emit(
        "continuum-presence",
        serde_json::json!({
            "source":source, "operation":id, "session":session, "phase":phase
        }),
    );
}

#[tauri::command]
async fn voice_inventory(state: State<'_, AppState>) -> Result<voice::Inventory> {
    Ok(voice::inventory(&state.data).await)
}

#[tauri::command]
fn voice_settings(state: State<'_, AppState>) -> Result<voice::Settings> {
    voice::load(&state.db)
}

#[tauri::command]
fn voice_save(state: State<'_, AppState>, config: voice::Settings) -> Result<()> {
    voice::save(&state.db, &config)?;
    if !config.enabled {
        state.voice.cancel_active();
    }
    Ok(())
}

#[tauri::command]
async fn voice_record(
    state: State<'_, AppState>,
    id: i64,
    events: Channel<voice::Event>,
) -> Result<Option<voice::Transcript>> {
    state
        .voice
        .record(state.voice_services(), id, |event| {
            events
                .send(event)
                .map_err(|_| "The voice window disconnected.".into())
        })
        .await
}

#[tauri::command]
fn voice_stop(state: State<'_, AppState>, id: i64, cancel: bool) -> Result<()> {
    state.voice.stop(id, cancel)
}

#[tauri::command]
async fn voice_speak(
    state: State<'_, AppState>,
    id: i64,
    preview: bool,
    response: Option<i64>,
    profile: Option<String>,
    events: Channel<voice::Event>,
) -> Result<bool> {
    state
        .voice
        .speak(
            state.voice_services(),
            id,
            preview,
            response,
            profile.as_deref(),
            |event| {
                events
                    .send(event)
                    .map_err(|_| "The voice window disconnected.".into())
            },
        )
        .await
}

#[tauri::command]
fn benchmark_index() -> Result<serde_json::Value> {
    serde_json::from_str(benchmark::NEXT_INDEX).map_err(|_| "Invalid benchmark catalog.".into())
}

#[tauri::command]
fn benchmark_reports(state: State<'_, AppState>) -> Result<Vec<benchmark::Report>> {
    benchmark::report(&state.data.join("benchmarks"))
}

#[tauri::command]
fn benchmark_pause(state: State<'_, AppState>, run: &str, paused: bool) -> Result<()> {
    benchmark::pause(&state.data.join("benchmarks"), run, paused)
}

#[tauri::command]
fn personality_profiles(state: State<'_, AppState>) -> Result<Vec<personality::Profile>> {
    personality::list(&*state.db.lock()?)
}

#[tauri::command]
fn personality_effective(
    state: State<'_, AppState>,
    scope: personality::Scope,
) -> Result<personality::Selection> {
    personality::resolve(&*state.db.lock()?, scope)
}

#[tauri::command]
fn personality_select(
    state: State<'_, AppState>,
    scope: personality::Scope,
    id: Option<&str>,
) -> Result<()> {
    personality::selections(&*state.db.lock()?, scope, id)
}

#[tauri::command]
fn personality_save(
    state: State<'_, AppState>,
    id: Option<&str>,
    revision: Option<u32>,
    definition: personality::Definition,
) -> Result<personality::Profile> {
    let existing = match (id, revision) {
        (None, None) => None,
        (Some(id), Some(revision)) => Some((id, revision)),
        _ => return Err("An existing personality requires its revision.".into()),
    };
    personality::save(&mut *state.db.lock()?, existing, definition)
}

#[tauri::command]
fn personality_delete(state: State<'_, AppState>, id: &str, revision: u32) -> Result<()> {
    personality::delete(&*state.db.lock()?, id, revision)
}

#[tauri::command]
fn personality_import(state: State<'_, AppState>, json: &str) -> Result<personality::Profile> {
    personality::import(&mut *state.db.lock()?, json)
}

#[tauri::command]
async fn personality_export(
    state: State<'_, AppState>,
    app: tauri::AppHandle,
    id: String,
) -> Result<bool> {
    use std::io::Write;
    use tauri_plugin_dialog::DialogExt;
    let content = personality::export(&*state.db.lock()?, &id)?;
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Export personality")
        .set_file_name("personality.json")
        .add_filter("Personality JSON", &["json"])
        .save_file(move |file| {
            let _ = sender.send(file);
        });
    let Some(file) = receiver
        .await
        .map_err(|_| "The save dialog closed unexpectedly.")?
    else {
        return Ok(false);
    };
    let path = file
        .into_path()
        .map_err(|_| "Choose a local JSON destination.")?;
    if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
        return Err("Choose a .json destination.".into());
    }
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|_| "Choose a new file name. Personality export does not replace files.")?;
    output
        .write_all(content.as_bytes())
        .and_then(|()| output.sync_all())
        .map_err(|_| "The personality file could not be saved.")?;
    Ok(true)
}

#[tauri::command]
async fn personality_live_preview(
    state: State<'_, AppState>,
    request: personality::preview::Request,
    events: Channel<personality::preview::Event>,
) -> Result<personality::preview::Receipt> {
    state
        .personality_preview
        .run(
            &state.goals,
            &state.generation,
            &state.runtime,
            &state.providers,
            request,
            |event| {
                events
                    .send(event)
                    .map_err(|_| "The preview window disconnected.".into())
            },
        )
        .await
}

#[tauri::command]
fn personality_cancel_preview(state: State<'_, AppState>, id: i64) -> Result<()> {
    state.personality_preview.cancel(id)
}

#[tauri::command]
fn conversations(state: State<'_, AppState>) -> Result<Vec<chat::Conversation>> {
    chat::conversations(&state.db)
}
#[tauri::command]
fn new_conversation(state: State<'_, AppState>, mode: &str, workspace: Option<i64>) -> Result<i64> {
    chat::create(&state.db, mode, workspace)
}
#[tauri::command]
fn messages(state: State<'_, AppState>, id: i64) -> Result<Vec<chat::Message>> {
    chat::messages(&state.db, id)
}
#[tauri::command]
fn edit_conversation(state: State<'_, AppState>, id: i64, title: &str, system: &str) -> Result<()> {
    chat::edit(&state.db, id, title, system)
}
#[tauri::command]
fn delete_conversation(state: State<'_, AppState>, id: i64, confirmed: bool) -> Result<()> {
    if !confirmed {
        return Err("Confirm conversation deletion.".into());
    }
    state.goals.when_idle(|| {
        chat::delete(&state.db, id)?;
        state.sandbox.invalidate_session(id)
    })
}
#[tauri::command]
async fn generate(
    state: State<'_, AppState>,
    id: i64,
    input: Option<String>,
    config: ModelConfig,
    events: Channel<chat::Event>,
) -> Result<String> {
    if let Some(text) = &input {
        let selection = state.tools.select(&state.db, Some(id), text, 4, true);
        if automatic_memory::command(text).is_none() {
            selection?;
        }
    }
    chat::generate(
        &state.db,
        &state.providers,
        &state.generation,
        |event| {
            events
                .send(event)
                .map_err(|_| "The chat window disconnected.".into())
        },
        id,
        input,
        config,
    )
    .await
}
#[tauri::command]
fn stop(state: State<'_, AppState>, id: i64) -> Result<()> {
    state.generation.stop(id)
}

#[tauri::command]
async fn discover_models(
    state: State<'_, AppState>,
    provider: ProviderKind,
    endpoint: Option<String>,
) -> Result<Vec<String>> {
    state.providers.models(provider, endpoint.as_deref()).await
}
#[tauri::command]
async fn model_metadata(
    state: State<'_, AppState>,
    config: ModelConfig,
) -> Result<provider::ModelMetadata> {
    state.providers.metadata(&config).await
}

#[tauri::command]
fn model_config(state: State<'_, AppState>) -> Result<ModelConfig> {
    let value: Option<String> = state
        .db
        .lock()?
        .query_row("SELECT value FROM settings WHERE key='model'", [], |r| {
            r.get(0)
        })
        .optional()
        .map_err(sql)?;
    match value {
        Some(value) => {
            serde_json::from_str(&value).map_err(|_| "Invalid stored model configuration.".into())
        }
        None => Ok(ModelConfig::default()),
    }
}

#[tauri::command]
fn save_config(
    state: State<'_, AppState>,
    config: ModelConfig,
    conversation: Option<i64>,
) -> Result<()> {
    provider::validate_config(&config)?;
    state
        .generation
        .when_idle(|| persist_model(&state.db, &config, conversation))
}

fn persist_model(db: &Database, config: &ModelConfig, conversation: Option<i64>) -> Result<()> {
    let mut db = db.lock()?;
    let tx = db.transaction().map_err(sql)?;
    let encoded = serde_json::to_string(config).map_err(|_| "Invalid model configuration.")?;
    let before: Option<String> = tx
        .query_row("SELECT value FROM settings WHERE key='model'", [], |r| {
            r.get(0)
        })
        .optional()
        .map_err(sql)?;
    let changed = before
        .as_deref()
        .and_then(|raw| serde_json::from_str::<ModelConfig>(raw).ok())
        .is_some_and(|previous| {
            previous.provider != config.provider
                || previous.model != config.model
                || previous.endpoint != config.endpoint
        });
    if changed {
        let message = tx
            .query_row(
                "SELECT max(id) FROM messages WHERE conversation_id=?1",
                [conversation],
                |r| r.get(0),
            )
            .map_err(sql)?;
        continuity::checkpoint(&tx, conversation, message, "Model switched", "model_switch")?;
    }
    tx.execute("INSERT INTO settings VALUES('model',?1) ON CONFLICT(key) DO UPDATE SET value=excluded.value",[encoded]).map_err(sql)?;
    tx.commit().map_err(sql)
}
#[tauri::command]
fn set_include_pins(state: State<'_, AppState>, enabled: bool) -> Result<()> {
    save_setting(
        &state.db,
        "include_pins",
        if enabled { "true" } else { "false" },
    )
}

fn save_setting(db: &Database, key: &str, value: &str) -> Result<()> {
    db.lock()?.execute("INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",params![key,value]).map_err(sql)?;
    Ok(())
}

#[tauri::command]
fn workspaces(state: State<'_, AppState>) -> Result<Vec<workspace::Workspace>> {
    workspace::list(&state.db)
}
#[tauri::command]
fn add_workspace(state: State<'_, AppState>, path: &str) -> Result<i64> {
    journal::run(
        &state.db,
        None,
        None,
        "workspace.register",
        "user_selected",
        || workspace::register(&state.db, path),
    )
}
#[tauri::command]
fn set_workspace_read(state: State<'_, AppState>, id: i64, enabled: bool) -> Result<()> {
    journal::run(
        &state.db,
        Some(id),
        None,
        "workspace.permission",
        if enabled { "granted" } else { "revoked" },
        || workspace::grant(&state.db, id, enabled),
    )?;
    if !enabled {
        state.sandbox.revoke(Some(id))?;
    }
    Ok(())
}
#[tauri::command]
fn workspace_entries(
    state: State<'_, AppState>,
    id: i64,
    path: &str,
) -> Result<Vec<workspace::Entry>> {
    workspace::entries(&state.db, id, path)
}
#[tauri::command]
fn workspace_read(state: State<'_, AppState>, id: i64, path: &str) -> Result<String> {
    workspace::read(&state.db, id, path)
}
#[tauri::command]
fn audit(state: State<'_, AppState>) -> Result<Vec<workspace::Audit>> {
    workspace::audit(&state.db)
}

#[tauri::command]
fn memory_records(
    state: State<'_, AppState>,
    scope: Option<i64>,
    search: &str,
) -> Result<Vec<memory::Record>> {
    memory::list(&state.db, scope, search)
}
#[tauri::command]
fn can_handle_memory_request(text: &str) -> bool {
    text.len() <= 256_000 && automatic_memory::command(text).is_some()
}
#[tauri::command]
fn automatic_memory_enabled(state: State<'_, AppState>) -> Result<bool> {
    automatic_memory::enabled(&*state.db.lock()?)
}
#[tauri::command]
fn set_automatic_memory(state: State<'_, AppState>, enabled: bool) -> Result<()> {
    automatic_memory::set_enabled(&state.db, enabled)
}
#[tauri::command]
fn memory_receipts(state: State<'_, AppState>, id: i64) -> Result<Vec<memory::Receipt>> {
    memory::receipts(&state.db, id)
}
#[tauri::command]
fn set_memory_recall(
    state: State<'_, AppState>,
    scope: Option<i64>,
    id: i64,
    allowed: bool,
) -> Result<()> {
    memory::set_recall(&state.db, scope, id, allowed)
}

#[tauri::command]
fn save_memory(
    state: State<'_, AppState>,
    scope: Option<i64>,
    id: Option<i64>,
    body: &str,
    pinned: bool,
    details: Option<memory::Details>,
) -> Result<()> {
    journal::run(
        &state.db,
        scope,
        None,
        "memory.save",
        "not_applicable",
        || {
            let mut db = state.db.lock()?;
            let tx = db.transaction().map_err(sql)?;
            memory::upsert(&tx, scope, id, body, pinned, &details.unwrap_or_default())?;
            tx.commit().map_err(sql)
        },
    )
}
#[tauri::command]
fn delete_memory(
    state: State<'_, AppState>,
    scope: Option<i64>,
    id: i64,
    confirmed: bool,
) -> Result<()> {
    if !confirmed {
        return Err("Confirm memory deletion.".into());
    }
    journal::run(&state.db, scope, None, "memory.delete", "confirmed", || {
        memory::delete(&state.db, scope, id)
    })
}

#[tauri::command]
fn checkpoints(state: State<'_, AppState>) -> Result<Vec<checkpoints::Checkpoint>> {
    checkpoints::list(&state.db)
}
#[tauri::command]
fn add_checkpoint(
    state: State<'_, AppState>,
    conversation: Option<i64>,
    label: &str,
) -> Result<()> {
    journal::run(
        &state.db,
        None,
        conversation,
        "checkpoint.create",
        "not_applicable",
        || checkpoints::create(&state.db, conversation, label),
    )
}
#[tauri::command]
fn app_status(state: State<'_, AppState>) -> Result<checkpoints::Status> {
    checkpoints::status(&state.db)
}
#[tauri::command]
fn verify_database(state: State<'_, AppState>) -> Result<String> {
    let connection = state.db.lock()?;
    db::verify(&connection)?;
    Ok("SQLite, foreign keys, and the memory index passed integrity checks.".into())
}

#[tauri::command]
async fn backup_database(state: State<'_, AppState>) -> Result<String> {
    let path = journal::run(
        &state.db,
        None,
        None,
        "database.backup",
        "not_applicable",
        || backups::manual(&state.db, &state.data.join("backups")),
    )?;
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
fn get_thresholds(state: State<'_, AppState>) -> Result<context::Thresholds> {
    let db = state.db.lock()?;
    context::thresholds(&db)
}

#[tauri::command]
fn set_thresholds(state: State<'_, AppState>, thresholds: context::Thresholds) -> Result<()> {
    let thresholds = thresholds.validate()?;
    save_setting(
        &state.db,
        "context_thresholds",
        &serde_json::to_string(&thresholds).map_err(|_| "Invalid thresholds.")?,
    )
}

#[tauri::command]
fn set_retrieval(state: State<'_, AppState>, enabled: bool) -> Result<()> {
    save_setting(
        &state.db,
        "retrieve_memory",
        if enabled { "true" } else { "false" },
    )
}

#[tauri::command]
fn embedding_model(state: State<'_, AppState>) -> Result<String> {
    let db = state.db.lock()?;
    Ok(db
        .query_row(
            "SELECT value FROM settings WHERE key='embedding_model'",
            [],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql)?
        .unwrap_or_default())
}

#[tauri::command]
fn set_embedding_model(state: State<'_, AppState>, model: &str) -> Result<()> {
    let model = model.trim();
    if model.len() > 250 || model.contains(char::is_whitespace) {
        return Err("Enter a valid LM Studio embedding model ID.".into());
    }
    save_setting(&state.db, "embedding_model", model)
}

#[tauri::command]
fn context_runs(state: State<'_, AppState>, session: i64) -> Result<Vec<context::Run>> {
    let db = state.db.lock()?;
    context::runs(&db, session)
}

#[tauri::command]
fn compaction_history(
    state: State<'_, AppState>,
    session: i64,
) -> Result<Vec<compaction::Version>> {
    let db = state.db.lock()?;
    compaction::list(&db, session)
}

#[tauri::command]
fn compact_context(state: State<'_, AppState>, session: i64) -> Result<Vec<compaction::Version>> {
    state.generation.when_idle(|| {
        state.runtime.when_idle(|| {
            let mut db = state.db.lock()?;
            let tx = db.transaction().map_err(sql)?;
            let versions = compaction::manual(&tx, session)?;
            tx.commit().map_err(sql)?;
            Ok(versions)
        })
    })
}

#[tauri::command]
fn focused_session(state: State<'_, AppState>) -> Result<Option<i64>> {
    let db = state.db.lock()?;
    continuity::focused_session(&db)
}

#[tauri::command]
fn focus_session(state: State<'_, AppState>, session: Option<i64>) -> Result<()> {
    save_setting(
        &state.db,
        "active_session",
        &session.map_or_else(String::new, |id| id.to_string()),
    )
}

#[tauri::command]
fn list_tasks(state: State<'_, AppState>, session: i64) -> Result<Vec<continuity::Task>> {
    let db = state.db.lock()?;
    continuity::tasks(&db, session)
}

#[tauri::command]
fn save_task(
    state: State<'_, AppState>,
    session: i64,
    id: Option<i64>,
    title: &str,
    done: bool,
) -> Result<()> {
    journal::run(
        &state.db,
        None,
        Some(session),
        "task.save",
        "not_applicable",
        || continuity::set_task(&state.db, session, id, title, done),
    )
}

#[tauri::command]
fn track_files(state: State<'_, AppState>, session: i64, paths: Vec<String>) -> Result<()> {
    journal::run(
        &state.db,
        None,
        Some(session),
        "workspace.baseline",
        "workspace_read_required",
        || continuity::track(&state.db, session, paths),
    )
}

#[tauri::command]
fn tracked_files(state: State<'_, AppState>, session: i64) -> Result<Vec<String>> {
    let db = state.db.lock()?;
    continuity::tracked(&db, session)
}

#[tauri::command]
fn recovery_incidents(state: State<'_, AppState>) -> Result<Vec<continuity::Incident>> {
    continuity::incidents(&state.db)
}

#[tauri::command]
fn dismiss_recovery(state: State<'_, AppState>, message: i64) -> Result<()> {
    continuity::dismiss(&state.db, message)
}

#[tauri::command]
fn review_checkpoint(state: State<'_, AppState>, id: i64) -> Result<continuity::Review> {
    let db = state.db.lock()?;
    continuity::review(&db, id)
}

#[tauri::command]
fn restore_checkpoint(state: State<'_, AppState>, id: i64, confirmed: bool) -> Result<i64> {
    if !confirmed {
        return Err("Confirm restoring saved task states.".into());
    }
    state.generation.when_idle(|| {
        journal::run(
            &state.db,
            None,
            None,
            "checkpoint.restore",
            "confirmed",
            || continuity::restore(&state.db, id, true),
        )
    })
}

#[tauri::command]
fn delete_checkpoint(state: State<'_, AppState>, id: i64, confirmed: bool) -> Result<()> {
    if !confirmed {
        return Err("Confirm checkpoint deletion.".into());
    }
    journal::run(
        &state.db,
        None,
        None,
        "checkpoint.delete",
        "confirmed",
        || checkpoints::delete(&state.db, id, true),
    )
}

#[tauri::command]
fn backup_history(state: State<'_, AppState>) -> Result<Vec<backups::Backup>> {
    backups::list(&state.data.join("backups"))
}

#[tauri::command]
fn backup_policy(state: State<'_, AppState>) -> Result<backups::Policy> {
    let db = state.db.lock()?;
    backups::policy(&db)
}

#[tauri::command]
fn set_backup_policy(state: State<'_, AppState>, policy: backups::Policy) -> Result<()> {
    backups::save_policy(&state.db, policy)
}

#[tauri::command]
async fn validate_backup(state: State<'_, AppState>, name: String) -> Result<()> {
    backups::validate(&state.data.join("backups"), &name)
}

#[tauri::command]
async fn restore_backup(
    state: State<'_, AppState>,
    name: String,
    confirmed: bool,
) -> Result<String> {
    state.telegram.stop()?;
    state.goals.when_idle(|| {
        state.runtime.when_idle(|| {
            let path = state.generation.when_idle(|| {
                state.tools.reset_after_restore(|| {
                    backups::restore(
                        &state.db,
                        &state.data.join("backups"),
                        &name,
                        confirmed,
                        Some(&state.data.join("last-integrity.json")),
                    )
                })
            })?;
            state.sandbox.revoke(None)?;
            Ok(path.to_string_lossy().into_owned())
        })
    })
}

#[tauri::command]
fn export_project(state: State<'_, AppState>, scope: i64, confirmed: bool) -> Result<String> {
    if !confirmed {
        return Err("Confirm exporting this project’s memories.".into());
    }
    memory::export_project(&state.db, &state.data.join("exports"), scope)
        .map(|path| path.to_string_lossy().into_owned())
}

#[tauri::command]
fn import_project(state: State<'_, AppState>, scope: i64, path: &str) -> Result<usize> {
    journal::run(
        &state.db,
        Some(scope),
        None,
        "memory.import",
        "user_selected",
        || memory::import_project(&state.db, scope, std::path::Path::new(path)),
    )
}

#[tauri::command]
fn memory_retention(
    state: State<'_, AppState>,
    scope: Option<i64>,
    days: u32,
    confirmed: bool,
) -> Result<usize> {
    memory::retention(&state.db, scope, days, confirmed)
}

fn read_integrity_cache(path: &std::path::Path) -> Result<Option<serde_json::Value>> {
    if !std::fs::symlink_metadata(path).is_ok_and(|item| item.is_file() && item.len() < 16384) {
        return Ok(None);
    }
    let bytes = std::fs::read(path).map_err(|_| "Cannot read prior integrity report.")?;
    let value: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|_| "Invalid prior integrity report.")?;
    if value["schema"]
        .as_u64()
        .is_some_and(|schema| schema != db::SCHEMA as u64)
    {
        return Ok(None);
    }
    Ok(Some(value))
}

fn periodic_integrity(db: &Database, data: &std::path::Path) -> Result<()> {
    let connection = db.lock()?;
    let interval: Option<String> = connection
        .query_row(
            "SELECT value FROM settings WHERE key='integrity_hours'",
            [],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql)?;
    let interval = interval
        .and_then(|hours| hours.parse::<u64>().ok())
        .unwrap_or(24);
    if interval == 0 {
        return Ok(());
    }
    let file = data.join("last-integrity.json");
    let due = read_integrity_cache(&file).ok().flatten().is_none()
        || std::fs::metadata(&file)
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|at| at.elapsed().ok())
            .is_none_or(|age| age.as_secs() >= interval * 3600);
    if due {
        match health::inspect(&connection, false) {
            Ok(report) => backups::atomic_json(&file, &report)?,
            Err(_) => backups::atomic_json(
                &file,
                &serde_json::json!({"check":"quick","sqlite_ok":false,"checked_unix":backups::now(),"error":"integrity_check_failed"}),
            )?,
        }
    }
    Ok(())
}

#[tauri::command]
fn recovery_status(state: State<'_, AppState>) -> Result<recovery::State> {
    recovery::status(&state.db, &state.data)
}

#[tauri::command]
async fn recover_primary(
    state: State<'_, AppState>,
    name: Option<String>,
    confirmed: bool,
) -> Result<()> {
    state
        .generation
        .when_idle(|| recovery::recover(&state.db, &state.data, name.as_deref(), confirmed))?;
    state.sandbox.revoke(None)
}

#[tauri::command]
async fn latest_verified_backup(state: State<'_, AppState>) -> Result<Option<String>> {
    backups::latest_verified(&state.data.join("backups"))
}

#[tauri::command]
async fn health_report(state: State<'_, AppState>, full: bool) -> Result<health::Report> {
    let connection = state.db.lock()?;
    let report = health::inspect(&connection, full)?;
    backups::atomic_json(&state.data.join("last-integrity.json"), &report)?;
    Ok(report)
}

#[tauri::command]
fn last_integrity(state: State<'_, AppState>) -> Result<Option<serde_json::Value>> {
    read_integrity_cache(&state.data.join("last-integrity.json"))
}

#[tauri::command]
fn set_integrity_interval(state: State<'_, AppState>, hours: u32) -> Result<()> {
    if hours > 720 {
        return Err("Choose an integrity interval of 0–720 hours.".into());
    }
    save_setting(&state.db, "integrity_hours", &hours.to_string())
}

#[tauri::command]
fn integrity_interval(state: State<'_, AppState>) -> Result<u32> {
    let connection = state.db.lock()?;
    let value: Option<String> = connection
        .query_row(
            "SELECT value FROM settings WHERE key='integrity_hours'",
            [],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql)?;
    Ok(value.and_then(|value| value.parse().ok()).unwrap_or(24))
}

#[tauri::command]
async fn export_diagnostics(state: State<'_, AppState>) -> Result<String> {
    recovery::diagnostics(&state.data, &state.db).map(|path| path.to_string_lossy().into_owned())
}

#[tauri::command]
fn operation_journal(state: State<'_, AppState>) -> Result<Vec<journal::Entry>> {
    let connection = state.db.lock()?;
    journal::list(&connection)
}

#[tauri::command]
fn memory_revisions(
    state: State<'_, AppState>,
    scope: Option<i64>,
    id: i64,
) -> Result<Vec<memory::Revision>> {
    memory::revisions(&state.db, scope, id)
}

#[tauri::command]
async fn tokenizer_status(state: State<'_, AppState>, config: ModelConfig) -> Result<String> {
    provider::validate_config(&config)?;
    let vocabulary = if config.model.trim().is_empty() {
        None
    } else {
        state
            .providers
            .metadata(&config)
            .await
            .ok()
            .and_then(|m| m.vocabulary_size)
    };
    Ok(state
        .providers
        .tokenizers
        .checked(&config, vocabulary)
        .kind()
        .into())
}

#[tauri::command]
async fn import_tokenizer(
    state: State<'_, AppState>,
    config: ModelConfig,
    path: String,
) -> Result<()> {
    let vocabulary = state
        .providers
        .metadata(&config)
        .await
        .ok()
        .and_then(|m| m.vocabulary_size);
    state
        .providers
        .tokenizers
        .import(&config, std::path::Path::new(&path), vocabulary)
}

#[tauri::command]
fn clear_tokenizer(state: State<'_, AppState>, config: ModelConfig, confirmed: bool) -> Result<()> {
    if !confirmed {
        return Err("Confirm removing the cached tokenizer.".into());
    }
    state.providers.tokenizers.clear(&config)
}

#[tauri::command]
async fn preview_context(
    state: State<'_, AppState>,
    config: ModelConfig,
    session: i64,
) -> Result<Option<context::Usage>> {
    provider::validate_config(&config)?;
    if config.model.trim().is_empty() {
        return Ok(None);
    }
    let mut selected = config.clone();
    let metadata = state.providers.metadata(&config).await.ok();
    if let Some(limit) = metadata
        .as_ref()
        .and_then(|m| m.loaded_context.or(m.maximum))
    {
        selected.context_limit = selected.context_limit.min(limit);
    }
    if selected.context_limit < 1024 {
        return Ok(None);
    }
    let counter = state
        .providers
        .tokenizers
        .checked(&selected, metadata.and_then(|m| m.vocabulary_size));
    let mut connection = state.db.lock()?;
    let tx = connection.transaction().map_err(sql)?;
    let user: Option<i64> = tx
        .query_row(
            "SELECT max(id) FROM messages WHERE conversation_id=?1 AND role='user'",
            [session],
            |r| r.get(0),
        )
        .map_err(sql)?;
    let preview = user
        .map(|user| {
            context::reconstruct_counted(
                &tx,
                session,
                user,
                selected.context_limit,
                selected.output_limit,
                &Default::default(),
                &counter,
            )
            .map(|prompt| prompt.usage)
        })
        .transpose();
    tx.rollback().map_err(sql)?;
    preview
}

#[tauri::command]
async fn agent_plan(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    session: i64,
    objective: agent::Objective,
    config: ModelConfig,
) -> Result<i64> {
    state
        .tools
        .select(&state.db, Some(session), &objective.text, 4, true)?;
    agent::plan_observed(
        &state.db,
        &state.providers,
        &state.generation,
        session,
        objective,
        config,
        |run, phase| emit_presence(&app, "agent", &run.to_string(), session, phase),
    )
    .await
}
#[tauri::command]
fn agent_runs(state: State<'_, AppState>, session: i64) -> Result<Vec<agent::Run>> {
    agent::list(&state.db, session)
}
#[tauri::command]
fn agent_mode(state: State<'_, AppState>, run: i64, mode: &str) -> Result<()> {
    agent::set_mode(&state.db, run, mode)
}
#[tauri::command]
fn agent_control(state: State<'_, AppState>, run: i64, action: &str) -> Result<()> {
    let session = agent::control(&state.db, run, action)?;
    if action == "cancel" {
        state.sandbox.invalidate_session(session)?;
    }
    if matches!(action, "pause" | "cancel") {
        state.generation.stop(session)?;
    }
    Ok(())
}
#[tauri::command]
fn agent_write_grant(
    state: State<'_, AppState>,
    workspace: i64,
    enabled: bool,
    confirmed: bool,
) -> Result<()> {
    agent::grant(&state.db, workspace, enabled, confirmed)
}
#[tauri::command]
fn agent_decide(state: State<'_, AppState>, id: i64, digest: &str, decision: &str) -> Result<()> {
    agent::decide(&state.db, id, digest, decision)
}
#[tauri::command]
fn agent_apply(state: State<'_, AppState>, id: i64, digest: &str) -> Result<()> {
    state
        .generation
        .when_idle(|| agent::apply(&state.db, id, digest))
}
#[tauri::command]
fn agent_command_inputs(
    state: State<'_, AppState>,
    id: i64,
    digest: &str,
    paths: Vec<String>,
) -> Result<execution::input::Manifest> {
    agent::command_inputs(&state.db, id, digest, paths)
}

#[tauri::command]
async fn runtime_status(app: tauri::AppHandle) -> Result<execution::runtime::Status> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        state.runtime.status(&state.db, &state.data)
    })
    .await
    .map_err(|_| "Runtime status worker stopped.")?
}

#[tauri::command]
fn runtime_set_profile(state: State<'_, AppState>, id: &str, enabled: bool) -> Result<()> {
    execution::runtime::set_profile(&state.db, id, enabled)
}

#[tauri::command]
fn runtime_preview(
    state: State<'_, AppState>,
    snapshot: &str,
    expected: Option<u32>,
) -> Result<execution::runtime::Preview> {
    execution::runtime::preview(&state.db, &state.sandbox, snapshot, expected)
}

#[tauri::command]
async fn runtime_approve(
    app: tauri::AppHandle,
    snapshot: String,
    binding: String,
    expected: Option<u32>,
) -> Result<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        execution::runtime::approve(
            &state.db,
            &state.sandbox,
            &state.data,
            &snapshot,
            &binding,
            expected,
        )
    })
    .await
    .map_err(|_| "Runtime approval worker stopped.")?
}

#[tauri::command]
async fn runtime_start(app: tauri::AppHandle, id: String) -> Result<()> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let started = std::cell::Cell::new(None);
        let result = state.runtime.start_observed(
            &state.db,
            &state.sandbox,
            &state.data,
            &id,
            |session, phase| {
                started.set(Some(session));
                emit_presence(&app, "runtime", &id, session, phase);
            },
        );
        if result.is_err() {
            if let Some(session) = started.get() {
                emit_presence(&app, "runtime", &id, session, "failed");
            }
        }
        result
    })
    .await
    .map_err(|_| "Runtime execution worker stopped.")?
}

#[tauri::command]
fn runtime_cancel(state: State<'_, AppState>, id: &str) -> Result<()> {
    state.runtime.cancel(&state.db, id)
}

#[tauri::command]
fn runtime_history(
    state: State<'_, AppState>,
    session: i64,
) -> Result<Vec<execution::runtime::Record>> {
    execution::runtime::history(&state.db, session)
}

#[tauri::command]
fn runtime_save_evidence(state: State<'_, AppState>, id: &str) -> Result<()> {
    execution::runtime::save_evidence(&state.db, id)
}

#[tauri::command]
fn runtime_recommend(
    state: State<'_, AppState>,
    workspace: i64,
) -> Result<Vec<execution::runtime::Recommendation>> {
    execution::runtime::recommend(&state.db, workspace)
}

#[tauri::command]
fn runtime_artifact_review(
    state: State<'_, AppState>,
    id: &str,
    format: &str,
) -> Result<execution::runtime::artifacts::Review> {
    execution::runtime::artifacts::review(&state.db, id, format)
}

#[tauri::command]
fn runtime_artifact_publish(
    state: State<'_, AppState>,
    id: &str,
    format: &str,
    binding: &str,
) -> Result<String> {
    execution::runtime::artifacts::publish(&state.db, id, format, binding)
}

#[tauri::command]
fn sandbox_status(state: State<'_, AppState>) -> Result<execution::sandbox::Status> {
    state.sandbox.status(&state.db)
}
#[tauri::command]
fn sandbox_limits(state: State<'_, AppState>, limits: execution::sandbox::Limits) -> Result<()> {
    state.sandbox.configure(&state.db, limits)
}
#[tauri::command]
fn sandbox_prepare(
    state: State<'_, AppState>,
    request: execution::sandbox::Request,
) -> Result<execution::sandbox::SnapshotStatus> {
    state.sandbox.prepare(&state.db, request)
}
#[tauri::command]
fn sandbox_discard(state: State<'_, AppState>, id: &str) -> Result<()> {
    state.sandbox.discard(&state.db, id)
}

#[tauri::command]
fn execution_backends() -> execution::Report {
    execution::report()
}
#[tauri::command]
fn agent_group_approve(
    state: State<'_, AppState>,
    run: i64,
    members: Vec<(i64, String)>,
) -> Result<i64> {
    agent::changes::approve(&state.db, run, members)
}
#[tauri::command]
fn agent_group_apply(state: State<'_, AppState>, id: i64, digest: &str) -> Result<()> {
    state
        .generation
        .when_idle(|| agent::changes::apply(&state.db, id, digest))
}
#[tauri::command]
fn agent_group_inspect(
    state: State<'_, AppState>,
    id: i64,
    acknowledge: bool,
) -> Result<Vec<agent::changes::Observation>> {
    agent::changes::inspect(&state.db, id, acknowledge)
}
#[tauri::command]
fn agent_task_create(
    state: State<'_, AppState>,
    run: i64,
    draft: agent_tasks::Draft,
) -> Result<i64> {
    agent_tasks::create(&state.db, run, draft)
}
#[tauri::command]
fn agent_verification_review(
    state: State<'_, AppState>,
    run: i64,
    observation: String,
    survived_mutation: Option<bool>,
) -> Result<()> {
    verification::record_review(
        &state.db,
        run,
        &observation,
        survived_mutation.unwrap_or(false),
    )
}

#[tauri::command]
fn agent_task_verify(state: State<'_, AppState>, id: i64) -> Result<()> {
    agent_tasks::verify(&state.db, id)
}
#[tauri::command]
fn agent_preview(state: State<'_, AppState>, id: i64) -> Result<agent::Proposal> {
    agent::preview(&state.db, id)
}
#[tauri::command]
fn agent_inspect(state: State<'_, AppState>, id: i64, mark_verified: bool) -> Result<String> {
    agent::inspect_interrupted(&state.db, id, mark_verified)
}
#[tauri::command]
fn agent_revert(state: State<'_, AppState>, id: i64) -> Result<i64> {
    agent::propose_revert(&state.db, id)
}
#[tauri::command]
fn agent_save_evidence(state: State<'_, AppState>, id: i64, confirmed: bool) -> Result<()> {
    agent::save_evidence(&state.db, id, confirmed)
}
#[tauri::command]
fn agent_registry() -> serde_json::Value {
    agent::registry()
}
#[tauri::command]
async fn agent_read_tool(
    state: State<'_, AppState>,
    session: i64,
    name: String,
    args: serde_json::Value,
) -> Result<serde_json::Value> {
    agent::read_tool(&state.db, session, &name, args)
}

#[tauri::command]
async fn intelligence_models(
    state: State<'_, AppState>,
) -> Result<intelligence::models::Inventory> {
    let mut inventory = intelligence::models::inventory(&state.providers).await;
    intelligence::observations(&state.db, &mut inventory)?;
    Ok(inventory)
}

#[tauri::command]
fn intelligence_evaluation() -> Result<serde_json::Value> {
    let qualification: serde_json::Value = serde_json::from_str(benchmark::QUALIFICATION)
        .map_err(|_| "Invalid evaluator qualification summary.")?;
    let results: serde_json::Value =
        serde_json::from_str(include_str!("../../benchmarks/intelligence-v062.json"))
            .map_err(|_| "Invalid local intelligence evidence.")?;
    let qualified = qualification["tasks"].as_array().map_or(0, |tasks| {
        tasks
            .iter()
            .filter(|row| row["status"] == "qualified")
            .count()
    });
    Ok(
        serde_json::json!({"qualification":{"suite":"genesis-v1.1","status":qualification["status"],"qualified":qualified,"total":5},
        "routing":intelligence::routing::rules_evaluation(),"evidence":results}),
    )
}

#[tauri::command]
fn intelligence_route_preview(request: &str) -> intelligence::routing::Recommendation {
    intelligence::routing::recommend(request)
}

#[tauri::command]
fn intelligence_resources() -> intelligence::resources::Sample {
    intelligence::resources::sample()
}

#[tauri::command]
fn goal_latest(state: State<'_, AppState>, session: i64) -> Result<Option<intelligence::Goal>> {
    intelligence::latest(&state.db, session)
}

#[tauri::command]
fn goal_create(
    state: State<'_, AppState>,
    session: i64,
    draft: intelligence::Draft,
) -> Result<i64> {
    intelligence::create(&state.db, session, draft)
}

#[tauri::command]
async fn goal_advance(state: State<'_, AppState>, id: i64) -> Result<()> {
    intelligence::advance(
        &state.goals,
        &state.db,
        &state.providers,
        &state.generation,
        id,
    )
    .await
}

#[tauri::command]
fn goal_control(state: State<'_, AppState>, id: i64, action: &str) -> Result<()> {
    intelligence::control(&state.goals, &state.db, id, action)
}

#[tauri::command]
fn goal_link_run(state: State<'_, AppState>, id: i64, run: i64) -> Result<()> {
    intelligence::link_run(&state.db, id, run)
}

#[tauri::command]
fn goal_finalize(state: State<'_, AppState>, id: i64, reviewed: bool) -> Result<()> {
    intelligence::finalize(&state.db, id, reviewed)
}

#[tauri::command]
fn tool_integrations(state: State<'_, AppState>) -> Result<Vec<tools::Integration>> {
    state.tools.integrations(&state.db)
}

#[tauri::command]
fn tool_catalog(
    state: State<'_, AppState>,
    session: Option<i64>,
) -> Result<Vec<tools::Descriptor>> {
    let mut catalog = state.tools.catalog(&state.db, session)?;
    for tool in &mut catalog {
        tool.schema = serde_json::Value::Null;
    }
    Ok(catalog)
}

#[tauri::command]
fn tool_schema(
    state: State<'_, AppState>,
    session: Option<i64>,
    id: &str,
) -> Result<serde_json::Value> {
    state.tools.schema(&state.db, session, id)
}

#[tauri::command]
fn tool_add_integration(state: State<'_, AppState>, name: &str, endpoint: &str) -> Result<String> {
    state.tools.add(&state.db, name, endpoint)
}

#[tauri::command]
async fn tool_integration_control(
    state: State<'_, AppState>,
    id: String,
    action: String,
) -> Result<()> {
    if action == "connect" {
        state.tools.connect(&state.db, &id).await
    } else {
        state.tools.configure(&state.db, &id, &action).await
    }
}

#[tauri::command]
async fn tool_link_github(
    app: tauri::AppHandle,
    resource: String,
    transport: tools::GitHubTransport,
) -> Result<()> {
    let resource = tools::github_resource(&resource)?;
    let (send, receive) = tokio::sync::oneshot::channel();
    let handle = app.clone();
    app.run_on_main_thread(move || {
        let result =
            tools::credentials::prompt(&resource, transport.endpoint()).and_then(|secret| {
                let state = handle.state::<AppState>();
                state
                    .tools
                    .github_link(&state.db, &resource, transport, &secret)
            });
        let _ = send.send(result);
    })
    .map_err(|_| "Could not open the native credential dialog.")?;
    receive
        .await
        .map_err(|_| "The native credential dialog closed unexpectedly.")?
}

#[tauri::command]
fn tool_revoke_session(state: State<'_, AppState>, session: i64) -> Result<()> {
    state.tools.revoke_grants(&state.db, session)
}

#[tauri::command]
fn tool_select(
    state: State<'_, AppState>,
    session: Option<i64>,
    text: &str,
    limit: usize,
) -> Result<tools::Selection> {
    state.tools.select(&state.db, session, text, limit, false)
}

#[tauri::command]
fn tool_propose(
    state: State<'_, AppState>,
    session: i64,
    tool: &str,
    arguments: serde_json::Value,
) -> Result<tools::Proposal> {
    state.tools.propose(&state.db, session, tool, arguments)
}

#[tauri::command]
fn tool_deny(state: State<'_, AppState>, id: &str) -> Result<()> {
    state.tools.deny(&state.db, id)
}

#[tauri::command]
async fn tool_approve_and_run(
    state: State<'_, AppState>,
    id: String,
    digest: String,
    arguments: serde_json::Value,
    decision: Option<String>,
) -> Result<tools::Output> {
    state
        .tools
        .execute_authorized(
            &state.db,
            &id,
            &digest,
            arguments,
            decision.as_deref().unwrap_or("once"),
        )
        .await
}

#[tauri::command]
fn tool_cancel(state: State<'_, AppState>, id: &str) -> Result<()> {
    state.tools.cancel(id)
}

#[tauri::command]
fn tool_history(state: State<'_, AppState>, session: i64) -> Result<serde_json::Value> {
    Ok(
        serde_json::json!({"activities":state.tools.history(&state.db,session)?, "selection":state.tools.recent_selection(&state.db,session)?, "grants":state.tools.grants(session)?}),
    )
}

#[tauri::command]
fn telegram_status(state: State<'_, AppState>) -> Result<telegram::Status> {
    state.telegram.status()
}

#[tauri::command]
async fn telegram_pair(app: tauri::AppHandle, user_id: String) -> Result<()> {
    let user = user_id
        .trim()
        .parse::<i64>()
        .ok()
        .filter(|id| *id > 0)
        .ok_or("Enter your numeric Telegram user ID.")?;
    let (send, receive) = tokio::sync::oneshot::channel();
    let handle = app.clone();
    app.run_on_main_thread(move || {
        let result = tools::credentials::prompt_secret(
            "Pair Telegram",
            &format!("Only direct messages from Telegram user {user} can control Continuum. Enter a token for a dedicated bot from BotFather. The token and user ID will be stored in Keychain. Listening starts separately."),
        ).and_then(|secret| handle.state::<AppState>().telegram.save(user, secret.trim()));
        let _ = send.send(result);
    }).map_err(|_| "Native credential dialog unavailable.")?;
    receive
        .await
        .map_err(|_| "Telegram pairing dialog closed.")?
}

#[tauri::command]
fn telegram_start(app: tauri::AppHandle, allow_stop: bool) -> Result<()> {
    let state = app.state::<AppState>();
    if !state.db.available()
        || state
            .shutdown_state
            .load(std::sync::atomic::Ordering::Acquire)
            != 0
    {
        return Err("Open a healthy Continuum profile before starting Telegram.".into());
    }
    let worker = state.telegram.start(allow_stop)?;
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        state
            .telegram
            .run(worker, |command| {
                if !state.db.available() {
                    return "Continuum is open. Storage needs local review.";
                }
                let stop = command == telegram::Command::StopChat;
                match state.generation.remote_chat(&state.db, stop) {
                    Ok(true) if stop => "Cancellation requested for the active Chat reply.",
                    Ok(true) => "Continuum is open. A Chat reply is running.",
                    Ok(false) => "Continuum is open. No Chat reply is running.",
                    Err(_) => "Chat status is unavailable. Check Continuum on your Mac.",
                }
            })
            .await;
    });
    Ok(())
}

#[tauri::command]
fn telegram_stop(state: State<'_, AppState>) -> Result<()> {
    state.telegram.stop()
}

#[tauri::command]
fn telegram_forget(state: State<'_, AppState>) -> Result<()> {
    state.telegram.forget()
}

#[cfg(test)]
#[test]
fn integrity_reports_for_older_schemas_are_not_displayed_as_current() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("last-integrity.json");
    std::fs::write(&path, br#"{"schema":5,"sqlite_ok":true}"#).unwrap();
    assert!(read_integrity_cache(&path).unwrap().is_none());
    std::fs::write(
        &path,
        serde_json::json!({"schema":db::SCHEMA,"sqlite_ok":true}).to_string(),
    )
    .unwrap();
    assert!(read_integrity_cache(&path).unwrap().is_some());
}

fn main() {
    if tools::serve_stdio_fixture() {
        return;
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let resolved = app.path().app_data_dir()?;
            let original_data = resolved.clone();
            let root = app.path().data_dir()?;
            let requested = std::env::args_os().any(|arg| arg == "--continuum-validation");
            let validated =
                validation_profile::check(&app.config().identifier, &root, &resolved, requested)?;
            #[cfg(debug_assertions)]
            let resolved = if validated.is_none() {
                std::env::var_os("CONTINUUM_TEST_DATA_DIR")
                    .map(PathBuf::from)
                    .filter(|path| path.is_absolute() && path.is_dir())
                    .unwrap_or(resolved)
            } else {
                resolved
            };
            let data = validated.unwrap_or(resolved);
            std::fs::create_dir_all(&data)?;
            let instance = OpenOptions::new()
                .create(true)
                .truncate(false)
                .write(true)
                .open(data.join("instance.lock"))?;
            FileExt::try_lock_exclusive(&instance)
                .map_err(|_| "Continuum is already running for this data directory.")?;
            let db = recovery::open(&data);
            let mut providers = ProviderManager::new()?;
            providers.use_local_tokenizers(data.join("tokenizers"));
            let credential_service = validation_profile::credential_service(
                &app.config().identifier,
                &original_data,
                &data,
            );
            app.manage(AppState {
                db,
                providers,
                generation: Default::default(),
                goals: Default::default(),
                personality_preview: Default::default(),
                voice: Default::default(),
                voice_download: Default::default(),
                shutdown_state: Default::default(),
                sandbox: Default::default(),
                runtime: Default::default(),
                tools: tools::Manager::with_credential_service(credential_service.clone())?,
                telegram: telegram::Manager::new(&format!("{credential_service}.telegram")),
                data,
                _instance: instance,
            });
            let startup = app.handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                let state = startup.state::<AppState>();
                let _ = state.runtime.recover(&state.db, &state.data);
            });
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    let handle = handle.clone();
                    let result = tauri::async_runtime::spawn_blocking(move || {
                        let state = handle.state::<AppState>();
                        if !state.db.available() {
                            return Ok(());
                        }
                        periodic_integrity(&state.db, &state.data)?;
                        backups::tick(&state.db, &state.data.join("backups"))
                    })
                    .await;
                    if !matches!(result, Ok(Ok(()))) {
                        eprintln!("Continuum automatic backup failed.");
                    }
                    tokio::time::sleep(std::time::Duration::from_secs(300)).await;
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            visual_export::save_visual_png,
            telegram_status,
            telegram_pair,
            telegram_start,
            telegram_stop,
            telegram_forget,
            setup_preferences,
            setup_save,
            setup_inventory,
            setup_install_voice,
            setup_cancel_voice,
            setup_remove_voice,
            appearance_settings,
            save_appearance_settings,
            voice_inventory,
            voice_settings,
            voice_save,
            voice_record,
            voice_stop,
            voice_speak,
            personality_profiles,
            personality_effective,
            personality_select,
            personality_save,
            personality_delete,
            personality_import,
            personality_export,
            personality_live_preview,
            personality_cancel_preview,
            benchmark_index,
            benchmark_reports,
            benchmark_pause,
            intelligence_models,
            intelligence_resources,
            intelligence_evaluation,
            intelligence_route_preview,
            goal_latest,
            goal_create,
            goal_advance,
            goal_control,
            goal_link_run,
            goal_finalize,
            tool_integrations,
            tool_catalog,
            tool_schema,
            tool_add_integration,
            tool_integration_control,
            tool_link_github,
            tool_revoke_session,
            tool_select,
            tool_propose,
            tool_deny,
            tool_approve_and_run,
            tool_cancel,
            tool_history,
            agent_plan,
            agent_runs,
            agent_mode,
            agent_control,
            agent_write_grant,
            agent_decide,
            agent_apply,
            execution_backends,
            sandbox_status,
            sandbox_limits,
            sandbox_prepare,
            sandbox_discard,
            runtime_status,
            runtime_set_profile,
            runtime_preview,
            runtime_approve,
            runtime_start,
            runtime_cancel,
            runtime_history,
            runtime_save_evidence,
            runtime_artifact_review,
            runtime_recommend,
            runtime_artifact_publish,
            agent_command_inputs,
            agent_group_approve,
            agent_group_apply,
            agent_group_inspect,
            agent_task_create,
            agent_task_verify,
            agent_verification_review,
            agent_preview,
            agent_inspect,
            agent_revert,
            agent_save_evidence,
            agent_registry,
            agent_read_tool,
            conversations,
            new_conversation,
            messages,
            edit_conversation,
            delete_conversation,
            generate,
            stop,
            discover_models,
            model_config,
            save_config,
            set_include_pins,
            workspaces,
            add_workspace,
            set_workspace_read,
            workspace_entries,
            workspace_read,
            audit,
            memory_records,
            can_handle_memory_request,
            automatic_memory_enabled,
            set_automatic_memory,
            memory_receipts,
            set_memory_recall,
            save_memory,
            delete_memory,
            checkpoints,
            add_checkpoint,
            app_status,
            verify_database,
            backup_database,
            model_metadata,
            get_thresholds,
            embedding_model,
            set_embedding_model,
            set_thresholds,
            set_retrieval,
            context_runs,
            compaction_history,
            compact_context,
            focused_session,
            focus_session,
            list_tasks,
            save_task,
            track_files,
            tracked_files,
            recovery_incidents,
            dismiss_recovery,
            review_checkpoint,
            restore_checkpoint,
            delete_checkpoint,
            backup_history,
            backup_policy,
            set_backup_policy,
            validate_backup,
            restore_backup,
            export_project,
            import_project,
            memory_retention,
            recovery_status,
            recover_primary,
            latest_verified_backup,
            health_report,
            last_integrity,
            set_integrity_interval,
            integrity_interval,
            export_diagnostics,
            operation_journal,
            memory_revisions,
            tokenizer_status,
            import_tokenizer,
            clear_tokenizer,
            preview_context
        ])
        .build(tauri::generate_context!())
        .expect("Continuum failed to start")
        .run(|app, event| match event {
            tauri::RunEvent::ExitRequested { code, api, .. } => {
                let state = app.state::<AppState>();
                let _ = state.telegram.stop();
                match state
                    .shutdown_state
                    .load(std::sync::atomic::Ordering::Acquire)
                {
                    2 => return,
                    1 => {
                        api.prevent_exit();
                        return;
                    }
                    _ => (),
                }
                let audio = state.voice.begin_shutdown();
                let download = state.voice_download.begin_shutdown();
                if audio || download {
                    api.prevent_exit();
                    state
                        .shutdown_state
                        .store(1, std::sync::atomic::Ordering::Release);
                    let app = app.clone();
                    tauri::async_runtime::spawn(async move {
                        let state = app.state::<AppState>();
                        let limit = std::time::Duration::from_secs(3);
                        let _ = tokio::join!(
                            state.voice.wait_for_idle(limit),
                            state.voice_download.wait_for_idle(limit),
                        );
                        state
                            .shutdown_state
                            .store(2, std::sync::atomic::Ordering::Release);
                        app.exit(code.unwrap_or(0));
                    });
                }
            }
            tauri::RunEvent::Exit => {
                let state = app.state::<AppState>();
                state.voice.cancel_active();
                let _ = state
                    .generation
                    .when_idle(|| continuity::shutdown(&state.db));
            }
            _ => {}
        });
}

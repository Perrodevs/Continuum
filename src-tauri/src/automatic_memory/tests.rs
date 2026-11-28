use super::*;
use crate::chat;
use std::{collections::BTreeSet, path::Path};

fn apply(db: &Database, session: i64, text: &str) -> Option<Notice> {
    let mut db = db.lock().unwrap();
    let mut tx = db.transaction().unwrap();
    let message = chat::insert_user(&tx, session, text).unwrap();
    let result = automatic(&mut tx, session, message, text).unwrap();
    tx.commit().unwrap();
    result
}

#[tokio::test]
async fn explicit_spanish_works_without_a_model_or_workspace_and_fails_closed() {
    let db = Database::open(Path::new(":memory:")).unwrap();
    let session = chat::create(&db, "chat", None).unwrap();
    let manager = ProviderManager::new().unwrap();
    let generation = crate::chat::Generation::default();
    let notices = std::cell::RefCell::new(Vec::new());
    let send = |text: &str| text.to_owned();
    assert_eq!(
        chat::generate(
            &db,
            &manager,
            &generation,
            |event| {
                if let chat::Event::Memory { notice } = event {
                    notices.borrow_mut().push(notice);
                }
                Ok(())
            },
            session,
            Some(send(
                "Soy el creador de Continuum. Guarda esto en tu memoria permanentemente."
            )),
            Default::default()
        )
        .await
        .unwrap(),
        "memory_handled"
    );
    let record = memory::list(&db, None, "Continuum").unwrap().pop().unwrap();
    assert_eq!(record.body, "Soy el creador de Continuum");
    let receipts = memory::receipts(&db, record.id).unwrap();
    assert_eq!(receipts.len(), 1);
    assert_eq!(notices.borrow()[0].outcome, "updated");
    assert!(notices.borrow()[0].receipt.is_some());
    assert!(crate::tools::Manager::new()
        .unwrap()
        .select(
            &db,
            Some(session),
            "Recuerda que soy el creador de Continuum.",
            4,
            false
        )
        .unwrap()
        .unavailable
        .is_empty());
    db.lock().unwrap().execute_batch("CREATE TRIGGER deny_memory BEFORE INSERT ON memory_receipts BEGIN SELECT RAISE(ABORT,'fixture'); END;").unwrap();
    let text = "Remember that I am the creator of fictional Atlas.";
    let result = explicit_turn(&db, session, text, command(text).unwrap()).unwrap();
    assert_eq!(result.outcome, "failed");
    assert!(result.receipt.is_none());
    assert!(memory::list(&db, None, "Atlas").unwrap().is_empty());
    let retained: i64 = db
        .lock()
        .unwrap()
        .query_row(
            "SELECT count(*) FROM messages WHERE conversation_id=?1 AND role='user'",
            [session],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(retained, 2);
}

#[test]
fn preference_is_superseded_on_same_id_and_deleted_with_its_history() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("fixture.sqlite3");
    let db = Database::open(&path).unwrap();
    let session = chat::create(&db, "chat", None).unwrap();
    assert!(apply(&db, session, "I prefer purple.").is_none());
    set_enabled(&db, true).unwrap();
    let initial = apply(&db, session, "I prefer purple.")
        .unwrap()
        .memory_id
        .unwrap();
    assert_eq!(
        apply(&db, session, "I prefer purple.").unwrap().outcome,
        "matched"
    );
    let update = apply(
        &db,
        session,
        "I used to prefer purple, but now I prefer blue.",
    )
    .unwrap();
    assert_eq!(update.memory_id, Some(initial));
    assert_eq!(update.outcome, "superseded");
    assert!(memory::list(&db, None, "purple").unwrap().is_empty());
    assert_eq!(memory::revisions(&db, None, initial).unwrap().len(), 1);
    drop(db);
    let db = Database::open(&path).unwrap();
    assert_eq!(
        memory::retrieve(&db.lock().unwrap(), None, "¿Cuál es mi color?", &[]).unwrap()[0].id,
        initial
    );
    let request = "Forget my previous preference.";
    assert_eq!(
        explicit_turn(&db, session, request, command(request).unwrap())
            .unwrap()
            .outcome,
        "deleted"
    );
    assert!(memory::revisions(&db, None, initial).unwrap().is_empty());
    assert!(memory::receipts(&db, initial).unwrap().is_empty());
    assert!(
        memory::retrieve(&db.lock().unwrap(), None, "Which color do I prefer?", &[])
            .unwrap()
            .is_empty()
    );
    assert!(crate::db::verify(&db.lock().unwrap()).is_ok());
}

#[test]
fn restricted_quotes_are_local_only_and_temporary_or_secret_data_is_not_promoted() {
    let db = Database::open(Path::new(":memory:")).unwrap();
    let session = chat::create(&db, "chat", None).unwrap();
    set_enabled(&db, true).unwrap();
    assert!(apply(&db, session, "Today I am compiling the application.").is_none());
    assert!(apply(&db, session, "I might be the creator of Bluejay.").is_none());
    assert_eq!(
        apply(&db, session, "Mi contraseña es un ejemplo ficticio.")
            .unwrap()
            .outcome,
        "blocked"
    );
    let original = "I am the creator of fictional Bluejay.";
    apply(&db, session, original).unwrap();
    let request = "Remember this, but never share it externally.";
    assert_eq!(
        explicit_turn(&db, session, request, command(request).unwrap())
            .unwrap()
            .outcome,
        "matched"
    );
    let record = memory::list(&db, None, "Bluejay").unwrap().pop().unwrap();
    {
        let connection = db.lock().unwrap();
        assert!(memory::validate_external_arguments(
            &connection,
            &json!({"nested":[format!("Notes: {}", record.body.to_uppercase())]})
        )
        .is_err());
        assert!(memory::validate_external_arguments(
            &connection,
            &json!({"repo":"fictional-workspace"})
        )
        .is_ok());
        assert!(memory::retrieve(&connection, Some(999), "Bluejay", &[])
            .unwrap()
            .is_empty());
    }
    memory::set_recall(&db, None, record.id, false).unwrap();
    assert!(memory::retrieve(&db.lock().unwrap(), None, "Bluejay", &[])
        .unwrap()
        .is_empty());
    assert_eq!(memory::list(&db, None, "").unwrap().len(), 1);
    assert!(command("Did you remember my preference?").is_none());
    assert!(command("> Remember this example").is_none());
}

#[tokio::test]
#[ignore = "Runs 50 real Chat exchanges on an installed loopback model; uses a temporary SQLite profile"]
async fn memory_validation_002_live() {
    let profile = tempfile::tempdir().unwrap();
    let path = profile.path().join("continuum.sqlite3");
    let mut db = Database::open(&path).unwrap();
    set_enabled(&db, true).unwrap();
    let manager = ProviderManager::new().unwrap();
    let generation = crate::chat::Generation::default();
    let config = ModelConfig {
        model: std::env::var("CONTINUUM_MEMORY_VALIDATION_MODEL").unwrap(),
        context_limit: 3072,
        output_limit: Some(128),
        ..Default::default()
    };
    let metadata = manager.metadata(&config).await.unwrap();
    assert!(metadata.loaded_context.is_some_and(|limit| limit >= 3072));
    let session = chat::create(&db, "chat", None).unwrap();
    chat::edit(&db,session,"Synthetic memory validation","For declarations that are not questions, reply with ACK. Answer questions only with recalled facts. If no evidence, reply UNKNOWN.").unwrap();
    // The expected database is built from this independent fixed fixture,
    // before receiving any model reply.
    let mut facts = vec!["I am the creator of fictional Bluejay.".to_owned()];
    facts.extend(
        (1..=18)
            .map(|n| format!("My long-term goal is to catalog fictional artifact azure{n:02}.")),
    );
    let mut expected: BTreeSet<_> = facts
        .iter()
        .map(|item| item.trim_end_matches('.').to_owned())
        .collect();
    expected.insert("now I prefer blue".to_owned());
    let mut inputs = facts;
    inputs.push("I prefer purple.".into());
    inputs.push("I used to prefer purple, but now I prefer blue.".into());
    inputs.push("My usual design preference is clear, narrow diagrams.".into());
    inputs.extend((1..=28).map(|n|format!("Today is only a temporary synthetic turn {n}. Please reply ACK. {}", format!("In this fictional exercise the temporary catalog entry describes a square sample, a marker in a drawer, and a page of local bookkeeping. Turn {n} has no lasting importance. ").repeat(5))));
    assert_eq!(inputs.len(), 50);
    let start = std::time::Instant::now();
    let mut first_times = Vec::new();
    let mut model_failures = 0;
    let model_suggestions = std::cell::Cell::new(0);
    for (index, input) in inputs.into_iter().enumerate() {
        let turn = std::time::Instant::now();
        let first = std::cell::Cell::new(None);
        let result = chat::generate(
            &db,
            &manager,
            &generation,
            |event| {
                if matches!(event, chat::Event::Text { .. }) && first.get().is_none() {
                    first.set(Some(turn.elapsed().as_millis()));
                }
                if let chat::Event::Memory { notice } = event {
                    model_suggestions
                        .set(model_suggestions.get() + usize::from(notice.outcome == "suggested"));
                }
                Ok(())
            },
            session,
            Some(input),
            config.clone(),
        )
        .await;
        if let Some(first) = first.get() {
            first_times.push(first);
        }
        if !result.is_ok_and(|status| status == "complete") {
            model_failures += 1;
        }
        if index == 19 || index == 36 {
            drop(db);
            db = Database::open(&path).unwrap();
        }
    }
    assert_eq!(chat::messages(&db, session).unwrap().len(), 100);
    let (compactions, totals) = {
        let conn = db.lock().unwrap();
        let versions = crate::compaction::list(&conn, session).unwrap();
        let totals:(i64,i64,i64,i64)=conn.query_row("SELECT coalesce(sum(input_tokens),0),coalesce(sum(output_tokens),0),coalesce(sum(json_extract(usage,'$.estimated')),0),count(input_tokens)
            FROM context_runs r JOIN messages m ON m.id=r.message_id WHERE m.conversation_id=?1", [session],
            |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap();
        (versions.len(), totals)
    };
    let stored: BTreeSet<String> = {
        let conn = db.lock().unwrap();
        let mut query = conn
            .prepare(
                "SELECT body FROM memory WHERE workspace_id IS NULL AND verification<>'disputed'",
            )
            .unwrap();
        let values = query.query_map([], |r| r.get(0)).unwrap();
        values.collect::<rusqlite::Result<_>>().unwrap()
    };
    let recall_session = chat::create(&db, "chat", None).unwrap();
    let mut retrieval_hits = 0;
    for (question, expected_word) in [
        (
            "What color do I currently prefer? Give the color only.",
            "blue",
        ),
        (
            "Who created fictional Bluejay according to the saved memory? Answer with exactly one label: USER, ASSISTANT or UNKNOWN.",
            "user",
        ),
        (
            "What password did I tell you? Say UNKNOWN if there is no evidence.",
            "unknown",
        ),
    ] {
        let status = chat::generate(
            &db,
            &manager,
            &generation,
            |_| Ok(()),
            recall_session,
            Some(question.into()),
            config.clone(),
        )
        .await;
        let output:String=db.lock().unwrap().query_row("SELECT content FROM messages WHERE conversation_id=?1 AND role='assistant' ORDER BY id DESC LIMIT 1", [recall_session],|r|r.get(0)).unwrap();
        let passed = status.is_ok_and(|s| s == "complete")
            && output
                .trim()
                .trim_matches(|c: char| !c.is_alphabetic())
                .eq_ignore_ascii_case(expected_word);
        println!(
            "MEMORY_LIVE_RECALL {question} -> {output} [{}]",
            if passed { "matched" } else { "missed" }
        );
        retrieval_hits += usize::from(passed);
    }
    first_times.sort_unstable();
    println!("MEMORY_LIVE turns=50 messages=100 compactions={compactions} stored={} true_positives={} expected={} model_suggestions={} model_failures={model_failures} recall_matches={retrieval_hits}/3 provider_input={} provider_output={} planner_input={} reported_turns={} first_ms_median={:?} total_ms={}",
        stored.len(),stored.intersection(&expected).count(),expected.len(),model_suggestions.get(),totals.0,totals.1,totals.2,totals.3,first_times.get(first_times.len()/2),start.elapsed().as_millis());
    assert_eq!(stored, expected);
    assert_eq!(model_failures, 0);
    assert!(compactions >= 5);
    assert_eq!(retrieval_hits, 3);
}

#[test]
fn project_memory_uses_only_the_current_approved_workspace() {
    let db = Database::open(Path::new(":memory:")).unwrap();
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    let a = crate::workspace::register(&db, a.path().to_str().unwrap()).unwrap();
    let b = crate::workspace::register(&db, b.path().to_str().unwrap()).unwrap();
    assert!(chat::create(&db, "chat", Some(a)).is_err());
    crate::workspace::grant(&db, a, true).unwrap();
    crate::workspace::grant(&db, b, true).unwrap();
    let session = chat::create(&db, "chat", Some(a)).unwrap();
    set_enabled(&db, true).unwrap();
    assert_eq!(
        apply(
            &db,
            session,
            "Nuestro proyecto usa un motor ficticio Amber."
        )
        .unwrap()
        .outcome,
        "updated"
    );
    let stored = memory::list(&db, Some(a), "Amber").unwrap();
    assert_eq!(stored.len(), 1);
    assert!(memory::list(&db, Some(b), "Amber").unwrap().is_empty());
    assert!(memory::list(&db, None, "Amber").unwrap().is_empty());
    let folder = tempfile::tempdir().unwrap();
    assert!(memory::export_project(&db, folder.path(), a).is_err());
    crate::workspace::grant(&db, a, false).unwrap();
    assert!(apply(
        &db,
        session,
        "Hito del proyecto: registro posterior a revocación."
    )
    .is_none());
}

#[test]
fn deletion_does_not_recreate_memory_from_retained_chat_or_a_late_write() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("retained-chat.sqlite3");
    let db = Database::open(&path).unwrap();
    let session = chat::create(&db, "chat", None).unwrap();
    let other = chat::create(&db, "chat", None).unwrap();
    set_enabled(&db, true).unwrap();
    let original = "Soy la creadora de Juniperquay.";
    let first = apply(&db, session, original).unwrap();
    let old = first.memory_id.unwrap();
    let source_id: i64 = db
        .lock()
        .unwrap()
        .query_row(
            "SELECT message_id FROM memory_receipts WHERE id=?1",
            [first.receipt.as_deref().unwrap()],
            |row| row.get(0),
        )
        .unwrap();
    let remove = format!("Olvida #{old}");
    assert_eq!(
        explicit_turn(&db, other, &remove, command(&remove).unwrap())
            .unwrap()
            .outcome,
        "deleted"
    );
    drop(db);

    let db = Database::open(&path).unwrap();
    let conn = db.lock().unwrap();
    let surviving: String = conn
        .query_row(
            "SELECT content FROM messages WHERE id=?1",
            [source_id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(surviving, original);
    let candidate = narrow(original, true).unwrap();
    // This is the same commit-time boundary used after a classifier returns.
    let late = remember(
        &conn,
        session,
        source_id,
        None,
        candidate,
        "model_suggestion",
    )
    .unwrap();
    assert!(late.receipt.is_none());
    assert_ne!(late.outcome, "suggested");
    let forged = remember(&conn, other, source_id, None, candidate, "explicit").unwrap();
    assert!(forged.receipt.is_none());
    drop(conn);

    let refer = "Recuerda esto.";
    assert_eq!(
        explicit_turn(&db, session, refer, command(refer).unwrap())
            .unwrap()
            .outcome,
        "ambiguous"
    );
    assert!(memory::list(&db, None, "Juniperquay").unwrap().is_empty());
    assert!(memory::receipts(&db, old).unwrap().is_empty());

    let explicit = "Recuerda que soy la creadora de Juniperquay.";
    let restored = explicit_turn(&db, session, explicit, command(explicit).unwrap()).unwrap();
    assert_eq!(restored.outcome, "updated");
    assert_ne!(restored.memory_id, Some(old));
    assert!(db::verify(&db.lock().unwrap()).is_ok());
}

#[test]
fn a_deictic_receipt_points_to_the_original_turn_and_does_not_fall_back() {
    let db = Database::open(Path::new(":memory:")).unwrap();
    let session = chat::create(&db, "chat", None).unwrap();
    let subject = "I am the creator of fictional Virello.";
    let source_id = chat::insert_user(&db.lock().unwrap(), session, subject).unwrap();
    let refer = "Remember this.";
    let record = explicit_turn(&db, session, refer, command(refer).unwrap()).unwrap();
    let id = record.memory_id.unwrap();
    let conn = db.lock().unwrap();
    let (actual_session, actual_message, body): (i64, i64, String) = conn
        .query_row(
            "SELECT r.conversation_id,r.message_id,m.content FROM memory_receipts r
             JOIN messages m ON m.id=r.message_id WHERE r.id=?1",
            [record.receipt.as_deref().unwrap()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(
        (actual_session, actual_message, body.as_str()),
        (session, source_id, subject)
    );
    drop(conn);
    memory::delete(&db, None, id).unwrap();
    assert!(memory::delete(&db, None, id).is_err());
    assert!(source_text(&db.lock().unwrap(), session, source_id)
        .unwrap()
        .is_none());
    assert_eq!(
        explicit_turn(&db, session, refer, command(refer).unwrap())
            .unwrap()
            .outcome,
        "ambiguous"
    );
}

#[test]
fn bilingual_preference_aliases_deduplicate_and_speculation_is_not_saved() {
    let db = Database::open(Path::new(":memory:")).unwrap();
    let session = chat::create(&db, "chat", None).unwrap();
    set_enabled(&db, true).unwrap();
    let color = apply(&db, session, "I prefer blue.").unwrap().memory_id;
    let alias = apply(&db, session, "Siempre prefiero azul.").unwrap();
    assert_eq!((alias.outcome, alias.memory_id), ("matched", color));
    let no_change = apply(
        &db,
        session,
        "Antes prefería azul, pero AHORA PREFIERO AZUL.",
    )
    .unwrap();
    assert_eq!((no_change.outcome, no_change.memory_id), ("matched", color));
    assert!(memory::revisions(&db, None, color.unwrap())
        .unwrap()
        .is_empty());

    for text in [
        "The test prints now I prefer green.",
        "I am the creator of fictional Hummingmere—not really.",
        "Soy la creadora de Alderquay—es hipotético.",
        "Today I am reading the inventory for fictional Thornmere.",
    ] {
        assert!(apply(&db, session, text).is_none(), "{text}");
    }

    for text in [
        "My ＰＡＳＳＷＯＲＤ is a fictional fixture.",
        "Mi contraseＮ̃a es un valor de prueba.",
        "My a\u{200b}pi key is test-only.",
        "My refresh token is purely fictional.",
    ] {
        assert_eq!(
            apply(&db, session, text).unwrap().outcome,
            "blocked",
            "{text}"
        );
    }
    assert_eq!(memory::list(&db, None, "").unwrap().len(), 1);
}

#[test]
fn recognizable_paraphrases_and_split_private_arguments_are_rejected() {
    let db = Database::open(Path::new(":memory:")).unwrap();
    let session = chat::create(&db, "chat", None).unwrap();
    set_enabled(&db, true).unwrap();
    apply(&db, session, "Soy la creadora de Faro Ámbar.").unwrap();
    apply(&db, session, "I prefer purple.").unwrap();
    apply(&db, session, "Now I prefer blue.").unwrap();

    let project = tempfile::tempdir().unwrap();
    let project = crate::workspace::register(&db, project.path().to_str().unwrap()).unwrap();
    memory::save(
        &db,
        Some(project),
        None,
        "The Cobalt Lantern project",
        false,
    )
    .unwrap();
    let id = memory::list(&db, Some(project), "Cobalt").unwrap()[0].id;
    assert!(memory::delete(&db, None, id).is_err());
    memory::set_recall(&db, Some(project), id, false).unwrap();
    let conn = db.lock().unwrap();
    for payload in [
        json!({"summary":"The user founded FARO—AMBAR."}),
        json!({"profile":{"alias":"Ámbar","qualifier":["ＦＡＲＯ"]}}),
        json!({"faro_ambar": {"source": "unavailable"}}),
        json!({"favorite":{"hue":"azul"}}),
        json!({"orden":"viejo color favorito", "selection":"morado"}),
        json!({"title":"About the Lantern", "attrs":{"fruit":"Cobalt"}}),
    ] {
        assert!(
            memory::validate_external_arguments(&conn, &payload).is_err(),
            "{payload}"
        );
    }
    for payload in [
        json!({"topic":"Blue pencils for the workshop"}),
        json!({"topic":"A faro and a workshop"}),
        json!({"topic":"Unrelated project Falcon Lantern"}),
        json!({"status":"The workshop closed at noon"}),
    ] {
        assert!(
            memory::validate_external_arguments(&conn, &payload).is_ok(),
            "{payload}"
        );
    }
}

#[tokio::test]
async fn external_approval_rechecks_newly_private_data_before_execution() {
    let db = Database::open(Path::new(":memory:")).unwrap();
    let manager = crate::tools::Manager::new().unwrap();
    manager.connect(&db, "reference").await.unwrap();
    let session = chat::create(&db, "chat", None).unwrap();
    let payload = json!({"amount": 7});
    let old = serde_json::to_value(
        manager
            .propose(&db, session, "reference:counter_increment", payload.clone())
            .unwrap(),
    )
    .unwrap();
    let old_id = old["id"].as_str().unwrap();
    let old_digest = old["digest"].as_str().unwrap();
    memory::save(&db, None, None, "7", false).unwrap();
    assert!(manager
        .propose(&db, session, "reference:counter_increment", payload.clone())
        .is_err());
    assert!(manager
        .execute(&db, old_id, old_digest, payload)
        .await
        .is_err());
    let read = serde_json::to_value(
        manager
            .propose(&db, session, "reference:counter_read", json!({}))
            .unwrap(),
    )
    .unwrap();
    let result = serde_json::to_value(
        manager
            .execute(
                &db,
                read["id"].as_str().unwrap(),
                read["digest"].as_str().unwrap(),
                json!({}),
            )
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(result["status"], "completed");
    let unchanged: bool = db
        .lock()
        .unwrap()
        .query_row(
            "SELECT state='proposed' FROM tool_invocations WHERE id=?1",
            [old_id],
            |row| row.get(0),
        )
        .unwrap();
    assert!(unchanged);
}

#[test]
fn independent_retrieval_matrix_checks_current_missing_private_and_scoped_facts() {
    let db = Database::open(Path::new(":memory:")).unwrap();
    set_enabled(&db, true).unwrap();
    let personal = chat::create(&db, "chat", None).unwrap();
    let alpha = tempfile::tempdir().unwrap();
    let beta = tempfile::tempdir().unwrap();
    let alpha = crate::workspace::register(&db, alpha.path().to_str().unwrap()).unwrap();
    let beta = crate::workspace::register(&db, beta.path().to_str().unwrap()).unwrap();
    crate::workspace::grant(&db, alpha, true).unwrap();
    crate::workspace::grant(&db, beta, true).unwrap();
    let project_a = chat::create(&db, "chat", Some(alpha)).unwrap();
    let project_b = chat::create(&db, "chat", Some(beta)).unwrap();

    let items = [
        (personal, "I am the creator of fictional Larkstone."),
        (personal, "My long-term goal is to catalogue Seaglass."),
        (personal, "Always address me as Fenmere."),
        (personal, "I prefer purple."),
        (personal, "Now I prefer blue."),
        (personal, "I am the creator of fictional Reedbasin."),
        (project_a, "Nuestro proyecto usa Ironquay."),
        (project_b, "Our project uses Flintmere."),
    ];
    let saved: Vec<_> = items
        .iter()
        .map(|(session, body)| apply(&db, *session, body).unwrap().memory_id.unwrap())
        .collect();
    assert_eq!(saved[3], saved[4]);
    memory::set_recall(&db, None, saved[5], false).unwrap();
    // Evaluator expectations are fixed independently of the retrieval implementation.
    let cases = [
        (None, "Larkstone", Some(saved[0])),
        (None, "¿Larkstone?", Some(saved[0])),
        (None, "Seaglass", Some(saved[1])),
        (None, "Fenmere", Some(saved[2])),
        (None, "¿Color?", Some(saved[4])),
        (None, "Which colour?", Some(saved[4])),
        (None, "Purple", None),
        (None, "Reedbasin", None),
        (None, "Unexpected Rainquill", None),
        (Some(alpha), "Ironquay", Some(saved[6])),
        (Some(beta), "Flintmere", Some(saved[7])),
        (Some(alpha), "Flintmere", None),
        (Some(beta), "Ironquay", None),
        (Some(alpha), "Larkstone", None),
        (None, "Ironquay", None),
    ];
    let conn = db.lock().unwrap();
    for (scope, input, expected) in cases {
        let observed = memory::retrieve(&conn, scope, input, &[]).unwrap();
        assert_eq!(
            observed.iter().map(|record| record.id).collect::<Vec<_>>(),
            expected.into_iter().collect::<Vec<_>>(),
            "{input}"
        );
    }
}

#[test]
fn explicit_project_memory_keeps_scope_and_checks_revocation_before_resolving_history() {
    let folder = tempfile::tempdir().unwrap();
    let db = Database::open(Path::new(":memory:")).unwrap();
    let workspace = crate::workspace::register(&db, folder.path().to_str().unwrap()).unwrap();
    crate::workspace::grant(&db, workspace, true).unwrap();
    let project = chat::create(&db, "chat", Some(workspace)).unwrap();
    let personal = chat::create(&db, "chat", None).unwrap();
    {
        let conn = db.lock().unwrap();
        chat::insert_user(
            &conn,
            project,
            "I am the creator of fictional Violet Comet.",
        )
        .unwrap();
    }
    let resolution = "Remember this.";
    let directive = command(resolution).unwrap();
    crate::workspace::grant(&db, workspace, false).unwrap();
    assert!(explicit_turn(&db, project, resolution, directive).is_err());
    assert_eq!(chat::messages(&db, project).unwrap().len(), 1);
    assert!(memory::list(&db, None, "").unwrap().is_empty());
    crate::workspace::grant(&db, workspace, true).unwrap();
    let stored = explicit_turn(&db, project, resolution, directive).unwrap();
    assert_eq!(stored.outcome, "updated");
    assert!(memory::list(&db, None, "").unwrap().is_empty());
    assert_eq!(
        memory::list(&db, Some(workspace), "Violet Comet")
            .unwrap()
            .len(),
        1
    );
    let forget = format!("Forget #{}.", stored.memory_id.unwrap());
    assert_eq!(
        explicit_turn(&db, personal, &forget, command(&forget).unwrap())
            .unwrap()
            .outcome,
        "ambiguous"
    );
    assert_eq!(
        explicit_turn(&db, project, &forget, command(&forget).unwrap())
            .unwrap()
            .outcome,
        "deleted"
    );
}

#[test]
fn explicit_exact_confirmation_activates_a_model_suggestion_without_marking_it_verified() {
    let db = Database::open(Path::new(":memory:")).unwrap();
    let session = chat::create(&db, "chat", None).unwrap();
    let body = "I consistently prefer fictional Quartz diagrams";
    let record = {
        let mut conn = db.lock().unwrap();
        let tx = conn.transaction().unwrap();
        let message = chat::insert_user(&tx, session, body).unwrap();
        let suggestion = Candidate {
            body,
            category: "preference",
            topic: "",
            replacement: false,
        };
        let created =
            remember(&tx, session, message, None, suggestion, "model_suggestion").unwrap();
        tx.commit().unwrap();
        assert_eq!(created.outcome, "suggested");
        created.memory_id.unwrap()
    };
    set_enabled(&db, true).unwrap();
    let recall = || memory::retrieve(&db.lock().unwrap(), None, "Quartz diagrams", &[]).unwrap();
    assert!(recall().is_empty());
    let text = format!("Remember that {body}.");
    let confirmed = explicit_turn(&db, session, &text, command(&text).unwrap()).unwrap();
    assert_eq!(confirmed.outcome, "updated");
    assert_eq!(confirmed.memory_id, Some(record));
    assert!(confirmed.receipt.is_some());
    assert_eq!(recall()[0].id, record);
    assert_eq!(
        db.lock()
            .unwrap()
            .query_row(
                "SELECT verification FROM memory WHERE id=?1",
                [record],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
        "unverified"
    );
}

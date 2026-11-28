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

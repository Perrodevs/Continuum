use crate::{
    backups, chat, context,
    db::{self, Database},
    memory,
    provider::{ModelConfig, ProviderKind},
    tokenizer, workspace,
};
use rusqlite::params;
use std::time::Instant;

#[test]
fn long_sessions_remain_bounded_and_recoverable() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("workspace");
    std::fs::create_dir(&project).unwrap();
    let path = directory.path().join("continuum.sqlite3");
    let db = Database::open(&path).unwrap();
    let scope = workspace::register(&db, project.to_str().unwrap()).unwrap();
    let session = chat::create(&db, "agent", Some(scope)).unwrap();
    {
        let mut connection = db.lock().unwrap();
        let tx = connection.transaction().unwrap();
        tx.execute(
            "INSERT INTO settings VALUES('retrieve_memory','true'),('include_pins','true')",
            [],
        )
        .unwrap();
        let details = memory::Details::default();
        for index in 0..2500 {
            let text = if index % 125 == 0 {
                format!("Index {index} documents SQLite durability.")
            } else {
                format!("Unique project note {index}")
            };
            memory::upsert(&tx, Some(scope), None, &text, false, &details).unwrap();
        }
        tx.commit().unwrap();
    }
    let timer = Instant::now();
    let loaded =
        memory::retrieve(&db.lock().unwrap(), Some(scope), "SQLite durability", &[]).unwrap();
    let retrieval = timer.elapsed();
    assert_eq!(loaded.len(), 12);
    assert!(loaded.iter().all(|record| record.body.contains("SQLite")));

    let counter = tokenizer::Counter::default();
    let fixture = "Verify the tokenizer and account for punctuation. 🙂".repeat(20);
    let timer = Instant::now();
    let first = counter.count(&fixture);
    let cold = timer.elapsed();
    let timer = Instant::now();
    assert_eq!(counter.count(&fixture), first);
    let warm = timer.elapsed();

    let mut inserted = 0;
    for count in [1000, 10000] {
        let mut conn = db.lock().unwrap();
        let tx = conn.transaction().unwrap();
        {
            let mut insert = tx
                .prepare(
                    "INSERT INTO messages(conversation_id,role,content,status,reply_to)
                VALUES(?1,?2,?3,'complete',?4)",
                )
                .unwrap();
            for index in (inserted..count).step_by(2) {
                insert.execute(params![session,"user",format!("Requirement {index}: Preserve SQLite history and verified project knowledge during recovery."),Option::<i64>::None]).unwrap();
                let reply = tx.last_insert_rowid();
                insert
                    .execute(params![
                        session,
                        "assistant",
                        format!(
                            "Test {index}: preserve state and verify recovered task decisions."
                        ),
                        reply
                    ])
                    .unwrap();
            }
        }
        tx.commit().unwrap();
        let user: i64 = conn
            .query_row("SELECT max(id) FROM messages WHERE role='user'", [], |r| {
                r.get(0)
            })
            .unwrap();
        let budget = if count == 1000 { 4096 } else { 131072 };
        let timer = Instant::now();
        let first = context::reconstruct_counted(
            &conn,
            session,
            user,
            budget,
            None,
            &Default::default(),
            &counter,
        )
        .unwrap();
        let cold = timer.elapsed();
        let timer = Instant::now();
        let second = context::reconstruct_counted(
            &conn,
            session,
            user,
            budget,
            None,
            &Default::default(),
            &counter,
        )
        .unwrap();
        let warm = timer.elapsed();
        assert_eq!(first.usage.omitted, second.usage.omitted);
        assert!(first.usage.estimated + first.usage.reserved <= budget);
        assert!(first.usage.omitted > 0);
        let pages: u64 = conn
            .query_row("PRAGMA page_count", [], |r| r.get(0))
            .unwrap();
        let page_size: u64 = conn
            .query_row("PRAGMA page_size", [], |r| r.get(0))
            .unwrap();
        eprintln!(
            "stress messages={count} db_bytes={} reconstruct_ms={:.2} cached_ms={:.2}",
            pages * page_size,
            cold.as_secs_f64() * 1000.0,
            warm.as_secs_f64() * 1000.0
        );
        inserted = count;
    }
    {
        let connection = db.lock().unwrap();
        let user = connection
            .query_row("SELECT max(id) FROM messages WHERE role='user'", [], |r| {
                r.get(0)
            })
            .unwrap();
        let prompt = context::reconstruct_counted(
            &connection,
            session,
            user,
            262144,
            Some(16384),
            &Default::default(),
            &counter,
        )
        .unwrap();
        assert!(prompt.usage.estimated + prompt.usage.reserved <= 262144);
        assert!(crate::compaction::list(&connection, session).unwrap().len() >= 2);
        assert_eq!(
            connection
                .query_row("SELECT count(*) FROM messages", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            10_000
        );
    }
    for index in 0..12 {
        crate::persist_model(
            &db,
            &ModelConfig {
                provider: if index % 2 == 0 {
                    ProviderKind::Ollama
                } else {
                    ProviderKind::LmStudio
                },
                model: format!("fixture-{index}"),
                ..Default::default()
            },
            Some(session),
        )
        .unwrap();
    }
    std::thread::scope(|threads| {
        for worker in 0..4 {
            let db = &db;
            threads.spawn(move || {
                for row in 0..25 {
                    memory::save(
                        db,
                        Some(scope),
                        None,
                        &format!("Concurrent worker {worker} item {row}"),
                        false,
                    )
                    .unwrap();
                }
            });
        }
    });
    let live = directory.path().join("backups");
    let timer = Instant::now();
    let copy = backups::manual(&db, &live).unwrap();
    let backup_ms = timer.elapsed().as_secs_f64() * 1000.0;
    assert!(copy.is_file());
    drop(db);
    let timer = Instant::now();
    let reopened = Database::open(&path).unwrap();
    let reopen_ms = timer.elapsed().as_secs_f64() * 1000.0;
    let connection = reopened.lock().unwrap();
    db::verify(&connection).unwrap();
    assert_eq!(
        connection
            .query_row("SELECT count(*) FROM memory", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        2600
    );
    assert_eq!(
        connection
            .query_row("SELECT count(*) FROM messages", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        10000
    );
    assert_eq!(
        connection
            .query_row(
                "SELECT count(*) FROM checkpoints WHERE label='Model switched'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        11
    );
    eprintln!("stress retrieval_ms={:.2} token_cold_us={:.2} token_cached_us={:.2} backup_ms={backup_ms:.2} reopen_ms={reopen_ms:.2}",
        retrieval.as_secs_f64()*1000.0,cold.as_secs_f64()*1_000_000.0,warm.as_secs_f64()*1_000_000.0);
}

#[test]
fn auto_compact_three_windows_preserve_history_and_recover() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.sqlite3");
    let db = Database::open(&path).unwrap();
    let session = chat::create(&db, "chat", None).unwrap();
    let counter = tokenizer::Counter::default();
    let mut expected_rows = 0;
    let mut cumulative = 0;
    let mut previous = 0;
    for cycle in 1..=3 {
        let mut conn = db.lock().unwrap();
        let tx = conn.transaction().unwrap();
        for step in 0..24 {
            let text = if cycle == 1 && step == 0 {
                "Original objective: maintain exact workspace authorization and verify SQLite results.".into()
            } else {
                format!(
                    "Requirement batch {cycle} step {step}: {}",
                    "Keep scoped decisions, verified evidence and pending tasks together. "
                        .repeat(15)
                )
            };
            cumulative += counter.count(&text);
            tx.execute("INSERT INTO messages(conversation_id,role,content,status) VALUES(?1,'user',?2,'complete')",params![session,text]).unwrap();
            expected_rows += 1;
        }
        tx.commit().unwrap();
        let user = conn
            .query_row(
                "SELECT max(id) FROM messages WHERE conversation_id=?1",
                [session],
                |r| r.get(0),
            )
            .unwrap();
        let clock = Instant::now();
        let prompt = context::reconstruct_counted(
            &conn,
            session,
            user,
            8192,
            None,
            &Default::default(),
            &counter,
        )
        .unwrap();
        assert!(prompt.new_compaction);
        assert!(prompt.compaction.unwrap() > previous);
        previous = prompt.compaction.unwrap();
        assert!(prompt.usage.estimated + prompt.usage.reserved <= 8192);
        assert!(prompt.messages.iter().any(|message| message
            .content
            .contains("maintain exact workspace authorization")));
        let repeated = context::reconstruct_counted(
            &conn,
            session,
            user,
            8192,
            None,
            &Default::default(),
            &counter,
        )
        .unwrap();
        assert!(!repeated.new_compaction);
        eprintln!("cycle={cycle} cumulative_estimated={cumulative} before={} after={} reserve={} elapsed_ms={:.2}",
            prompt.usage.before_compaction,prompt.usage.estimated,prompt.usage.reserved,clock.elapsed().as_secs_f64()*1000.0);
    }
    assert!(cumulative >= 32768);
    drop(db);
    let recovered = Database::open(&path).unwrap();
    let conn = recovered.lock().unwrap();
    assert_eq!(crate::compaction::list(&conn, session).unwrap().len(), 3);
    assert_eq!(
        conn.query_row(
            "SELECT count(*) FROM messages WHERE conversation_id=?1",
            [session],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        expected_rows
    );
    db::verify(&conn).unwrap();
}

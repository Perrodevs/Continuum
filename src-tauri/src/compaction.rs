use crate::{
    db::{sql, Result},
    integrity::digest,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize)]
pub struct Excerpt {
    pub message_id: i64,
    pub role: String,
    pub section: String,
    pub text: String,
}

#[derive(Deserialize, Serialize)]
pub struct Summary {
    pub through: i64,
    #[serde(default)]
    pub manual: bool,
    pub excerpts: Vec<Excerpt>,
    #[serde(default)]
    pub tasks: Vec<crate::continuity::Task>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_evidence: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<serde_json::Value>,
}

#[derive(Serialize)]
pub struct Version {
    pub id: i64,
    version: i64,
    created_at: String,
    pub summary: Option<Summary>,
}

fn section(role: &str, text: &str) -> &'static str {
    let lower = text.to_lowercase();
    [
        (
            "Requirements",
            &["requirement", "must", "requisito", "debe"][..],
        ),
        ("Tests", &["test", "prueba", "passed"][..]),
        (
            "Errors and unresolved issues",
            &["error", "failed", "blocked", "pendiente"][..],
        ),
        (
            "Architecture decisions",
            &["architecture", "decision", "arquitectura"][..],
        ),
        (
            "Files",
            &["modified file", "changed file", "archivo", ".rs", ".ts"][..],
        ),
        (
            "Completed work",
            &["completed", "implemented", "terminado"][..],
        ),
        ("Next action", &["next", "siguiente"][..]),
    ]
    .into_iter()
    .find_map(|(label, keywords)| {
        keywords
            .iter()
            .any(|word| lower.contains(word))
            .then_some(label)
    })
    .unwrap_or(if role == "user" {
        "User requests"
    } else {
        "Prior response"
    })
}

fn excerpt(text: &str) -> String {
    text.chars().take(180).collect()
}

pub fn validate(
    db: &Connection,
    session: i64,
    encoded: &str,
    checksum: &str,
) -> Result<Option<Summary>> {
    if digest(encoded) != checksum {
        return Ok(None);
    }
    let Ok(summary) = serde_json::from_str::<Summary>(encoded) else {
        return Ok(None);
    };
    if (summary.excerpts.is_empty()
        && summary.agent.is_none()
        && summary.tool_evidence.is_empty()
        && summary.goal.is_none())
        || summary.excerpts.len() > 18
        || summary.tasks.len() > 100
        || summary.tool_evidence.len() > 8
    {
        return Ok(None);
    }
    if let Some(goal) = summary.goal.as_ref() {
        let id = goal["goal"].as_i64().unwrap_or_default();
        if !db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM intelligence_goals WHERE id=?1 AND session_id=?2)",
                params![id, session],
                |row| row.get::<_, bool>(0),
            )
            .map_err(sql)?
        {
            return Ok(None);
        }
    }
    for id in &summary.tool_evidence {
        if !db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM tool_invocations WHERE id=?1 AND session_id=?2)",
                params![id, session],
                |row| row.get::<_, bool>(0),
            )
            .map_err(sql)?
        {
            return Ok(None);
        }
    }
    for item in &summary.excerpts {
        if item.message_id > summary.through || item.text.is_empty() {
            return Ok(None);
        }
        let source = db.query_row("SELECT role,content FROM messages WHERE id=?1 AND conversation_id=?2 AND status='complete'",
            params![item.message_id,session], |r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?))).optional().map_err(sql)?;
        if !source.is_some_and(|(role, text)| {
            role == item.role
                && excerpt(&text) == item.text
                && (item.section == "Original objective" || item.section == section(&role, &text))
        }) {
            return Ok(None);
        }
    }
    Ok(Some(summary))
}

pub fn list(db: &Connection, session: i64) -> Result<Vec<Version>> {
    let mut query = db.prepare("SELECT id,version,created_at,summary,checksum FROM compactions WHERE conversation_id=?1 ORDER BY version DESC LIMIT 30").map_err(sql)?;
    let rows = query
        .query_map([session], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
            ))
        })
        .map_err(sql)?;
    rows.map(|row| {
        let (id, version, created_at, encoded, hash) = row.map_err(sql)?;
        Ok(Version {
            id,
            version,
            created_at,
            summary: validate(db, session, &encoded, &hash)?,
        })
    })
    .collect()
}

pub fn ensure(db: &Connection, session: i64, through: i64) -> Result<(Option<Version>, bool)> {
    save(db, session, through, false)
}

fn save(
    db: &Connection,
    session: i64,
    through: i64,
    manual: bool,
) -> Result<(Option<Version>, bool)> {
    if !safe_boundary(db)? {
        return Err(
            "Wait for active workspace writes or guest execution to finish before compacting."
                .into(),
        );
    }
    let agent = agent_state(db, session)?;
    let tasks = crate::continuity::tasks(db, session)?;
    let tool_evidence = crate::tools::snapshot_refs(db, session)?;
    let goal = crate::intelligence::context_reference(db, session)?;
    let previous = list(db, session)?.into_iter().find(|row| {
        row.summary.as_ref().is_some_and(|s| {
            s.through == through
                && s.agent == agent
                && s.tasks == tasks
                && s.tool_evidence == tool_evidence
                && s.goal == goal
                && (!manual || s.manual)
        })
    });
    if previous.is_some() {
        return Ok((previous, false));
    }
    let columns = |r: &rusqlite::Row<'_>| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    };
    let first = db.query_row("SELECT id,role,content FROM messages WHERE conversation_id=?1 AND id<=?2 AND role='user' AND status='complete' ORDER BY id LIMIT 1",params![session,through],columns).optional().map_err(sql)?;
    let mut query = db.prepare("SELECT m.id,m.role,m.content FROM messages m WHERE m.conversation_id=?1 AND m.id<=?2 AND m.status='complete' AND length(m.content)>0
        AND (m.reply_to IS NULL OR NOT EXISTS(SELECT 1 FROM messages n WHERE n.reply_to=m.reply_to AND n.id>m.id AND n.id<=?2 AND n.status='complete'))
        ORDER BY m.id DESC LIMIT 64").map_err(sql)?;
    let mut excerpts = Vec::new();
    if let Some((id, role, text)) = first {
        excerpts.push(Excerpt {
            message_id: id,
            role,
            section: "Original objective".into(),
            text: excerpt(&text),
        });
    }
    let mut sections = std::collections::HashSet::new();
    for row in query
        .query_map(params![session, through], columns)
        .map_err(sql)?
    {
        let (id, role, text) = row.map_err(sql)?;
        let group = section(&role, &text);
        if excerpts.iter().all(|item| item.message_id != id) && sections.insert(group) {
            excerpts.push(Excerpt {
                message_id: id,
                role,
                section: group.into(),
                text: excerpt(&text),
            });
        }
    }
    if excerpts.is_empty() && agent.is_none() && tool_evidence.is_empty() && goal.is_none() {
        return Ok((None, false));
    }
    let encoded = serde_json::to_string(&Summary {
        through,
        manual,
        excerpts,
        tasks,
        agent,
        tool_evidence,
        goal,
    })
    .map_err(|_| "Cannot encode context compaction.")?;
    let checksum = digest(&encoded);
    let summary = validate(db, session, &encoded, &checksum)?
        .ok_or("Compaction failed source validation.")?;
    db.execute("INSERT INTO compactions(conversation_id,version,summary,checksum)
        VALUES(?1,(SELECT coalesce(max(version),0)+1 FROM compactions WHERE conversation_id=?1),?2,?3)",
        params![session,encoded,checksum]).map_err(sql)?;
    let id = db.last_insert_rowid();
    let (version, created_at) = db
        .query_row(
            "SELECT version,created_at FROM compactions WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(sql)?;
    Ok((
        Some(Version {
            id,
            version,
            created_at,
            summary: Some(summary),
        }),
        true,
    ))
}

/// Called under the database lock. A guest records its running lifecycle before executing.
pub fn safe_boundary(db: &Connection) -> Result<bool> {
    db.query_row("SELECT NOT EXISTS(SELECT 1 FROM runtime_commands WHERE state IN ('preparing','starting','running','stopping'))
        AND NOT EXISTS(SELECT 1 FROM agent_proposals WHERE state='applying')
        AND NOT EXISTS(SELECT 1 FROM agent_change_sets WHERE state='applying')
        AND NOT EXISTS(SELECT 1 FROM tool_invocations WHERE state='running')
        AND NOT EXISTS(SELECT 1 FROM intelligence_goals WHERE state='running')", [], |r| r.get(0)).map_err(sql)
}

fn agent_state(db: &Connection, session: i64) -> Result<Option<serde_json::Value>> {
    let value = db.query_row("SELECT json_object(
        'run',r.id,'objective',r.objective,'stage',r.state,'checkpoint',r.checkpoint_id,'error',r.error,
        'permissions',json_object('read',p.read_enabled,'write',p.agent_write),
        'dependencies',json_extract(a.details,'$.dependencies'),'budget',json_extract(a.details,'$.budget'),'finish_reason',json_extract(a.details,'$.termination'),'requirements',json_extract(a.details,'$.requirements'),'sources',json_extract(a.details,'$.sources'),
        'tasks',json((SELECT json_group_array(json_object('id',id,'title',title,'criterion',criterion,'verified',verified_at IS NOT NULL,
                    'journal',evidence_journal_id)) FROM (SELECT * FROM agent_tasks WHERE run_id=r.id ORDER BY id LIMIT 32))),
        'precision_batches',coalesce(json_array_length(r.plan_json,'$.precision_edits'),0),
        'operations',json((SELECT json_group_array(json_object('id',id,'path',path,'state',state,'digest',digest,'before_hash',before_hash,'after_hash',after_hash,
                    'command',CASE WHEN kind='command' THEN json(after_text) END))
                    FROM (SELECT * FROM agent_proposals WHERE run_id=r.id ORDER BY id LIMIT 12))),
        'executions',json((SELECT json_group_array(json_object('journal',journal_id,'exit',exit_code,'verified',verified,'state',state))
                    FROM (SELECT * FROM runtime_commands WHERE run_id=r.id ORDER BY rowid DESC LIMIT 12))))
        FROM agent_runs r JOIN permissions p ON p.workspace_id=r.workspace_id
        LEFT JOIN planning_attempts a ON a.run_id=r.id AND a.attempt=(SELECT max(attempt) FROM planning_attempts WHERE run_id=r.id)
        WHERE r.session_id=?1 AND p.read_enabled
        ORDER BY r.id DESC LIMIT 1", [session], |r| r.get::<_,String>(0)).optional().map_err(sql)?
        .map(|encoded|serde_json::from_str::<serde_json::Value>(&encoded).map_err(|_|"Cannot encode Agent continuation evidence.".to_owned())).transpose()?;
    let Some(mut value) = value else {
        return Ok(None);
    };
    if let Some(run) = value["run"].as_i64() {
        value["retry_usage"] = serde_json::json!(crate::agent::adaptive::usage(db, run)?);
        value["verification"] = crate::verification::snapshot_refs(db, run)?;
    }
    Ok(Some(value))
}

pub fn manual(db: &Connection, session: i64) -> Result<Vec<Version>> {
    let through = db.query_row("SELECT coalesce(max(id),0) FROM messages WHERE conversation_id=?1 AND status='complete'",
        [session], |r| r.get(0)).map_err(sql)?;
    let (version, _) = save(db, session, through, true)?;
    if version.is_none() {
        return Err("There is no completed conversation or Agent evidence to compact.".into());
    }
    list(db, session)
}

pub fn latest_before(db: &Connection, session: i64, boundary: i64) -> Result<Option<Version>> {
    Ok(list(db, session)?.into_iter().find(|version| {
        version
            .summary
            .as_ref()
            .is_some_and(|summary| summary.through <= boundary)
    }))
}

pub fn manual_boundary(db: &Connection, session: i64, current: i64) -> Result<Option<i64>> {
    Ok(list(db, session)?.into_iter().find_map(|version| {
        version
            .summary
            .filter(|summary| summary.manual && summary.through < current)
            .map(|summary| summary.through)
    }))
}

pub struct AgentHistory {
    pub before: usize,
    pub through: i64,
    pub messages: Vec<(i64, String, String)>,
}

pub fn agent_history(
    db: &Connection,
    session: i64,
    capacity: usize,
    counter: &crate::tokenizer::Counter,
) -> Result<AgentHistory> {
    let mut query = db.prepare("SELECT id,role,content FROM messages m WHERE conversation_id=?1 AND status='complete'
        AND (reply_to IS NULL OR NOT EXISTS(SELECT 1 FROM messages n WHERE n.reply_to=m.reply_to AND n.id>m.id AND n.status='complete'))
        ORDER BY id DESC").map_err(sql)?;
    let mut rows = query.query([session]).map_err(sql)?;
    let mut history = AgentHistory {
        before: 0,
        through: 0,
        messages: Vec::new(),
    };
    while let Some(row) = rows.next().map_err(sql)? {
        let id = row.get(0).map_err(sql)?;
        let role = row.get(1).map_err(sql)?;
        let text: String = row.get(2).map_err(sql)?;
        history.before += counter.count(&text);
        if history.through != 0 || history.before > capacity {
            if history.through == 0 {
                history.through = id;
            }
        } else {
            history.messages.push((id, role, text));
        }
    }
    history.messages.reverse();
    Ok(history)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_changes_refresh_a_snapshot_without_new_messages() {
        let db = crate::db::Database::open(std::path::Path::new(":memory:")).unwrap();
        let session = crate::chat::create(&db, "chat", None).unwrap();
        let connection = db.lock().unwrap();
        connection
            .execute(
                "INSERT INTO messages(conversation_id,role,content,status)
            VALUES(?1,'user','Keep the original objective','complete')",
                [session],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO tasks(id,conversation_id,title) VALUES(1,?1,'Review fixture')",
                [session],
            )
            .unwrap();
        let first = manual(&connection, session).unwrap();
        assert!(!first[0].summary.as_ref().unwrap().tasks[0].done);
        connection
            .execute("UPDATE tasks SET done=1 WHERE id=1", [])
            .unwrap();
        let second = manual(&connection, session).unwrap();
        assert_ne!(first[0].id, second[0].id);
        assert!(second[0].summary.as_ref().unwrap().tasks[0].done);
        assert_eq!(manual(&connection, session).unwrap()[0].id, second[0].id);
    }

    #[test]
    fn manual_versions_are_transactional_and_guest_boundary_is_enforced() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("compact.sqlite3");
        let db = crate::db::Database::open(&path).unwrap();
        let session = crate::chat::create(&db, "chat", None).unwrap();
        {
            let mut conn = db.lock().unwrap();
            conn.execute("INSERT INTO messages(conversation_id,role,content,status) VALUES(?1,'user','Keep the original objective','complete')",[session]).unwrap();
            {
                let tx = conn.transaction().unwrap();
                assert_eq!(manual(&tx, session).unwrap().len(), 1);
                // Drop the uncommitted transaction to reproduce an interruption before publication.
            }
            assert!(list(&conn, session).unwrap().is_empty());
            conn.execute("INSERT INTO runtime_commands(id,snapshot,binding,fingerprint,paths_json,limits_json,command_json,backend,state,expires_at,profile)
                VALUES('fixture','snapshot','binding','hash','[]','{}','{}','vm','running',0,'python')",[]).unwrap();
            assert!(manual(&conn, session).is_err());
            conn.execute(
                "UPDATE runtime_commands SET state='completed' WHERE id='fixture'",
                [],
            )
            .unwrap();
            assert_eq!(manual(&conn, session).unwrap().len(), 1);
            assert_eq!(manual(&conn, session).unwrap().len(), 1);
        }
        drop(db);
        let recovered = crate::db::Database::open(&path).unwrap();
        assert!(
            list(&recovered.lock().unwrap(), session).unwrap()[0]
                .summary
                .as_ref()
                .unwrap()
                .manual
        );
    }
}

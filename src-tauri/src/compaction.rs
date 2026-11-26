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
    through: i64,
    pub excerpts: Vec<Excerpt>,
    #[serde(default)]
    pub tasks: Vec<crate::continuity::Task>,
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
    if summary.excerpts.is_empty() || summary.excerpts.len() > 18 || summary.tasks.len() > 100 {
        return Ok(None);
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
    let previous = list(db, session)?
        .into_iter()
        .find(|row| row.summary.as_ref().is_some_and(|s| s.through == through));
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
    if excerpts.is_empty() {
        return Ok((None, false));
    }
    let encoded = serde_json::to_string(&Summary {
        through,
        excerpts,
        tasks: crate::continuity::tasks(db, session)?,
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

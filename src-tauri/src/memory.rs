use crate::db::{sql, Database, Result};
use rusqlite::{params, Connection, Row};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const COLUMNS: &str =
    "m.id,m.workspace_id,m.body,m.pinned,m.provenance,m.updated_at,m.category,m.created_at,
    m.importance,m.verification,m.topic,m.source,m.recall_enabled,
    EXISTS(SELECT 1 FROM memory_receipts mr WHERE mr.memory_id=m.id
        AND mr.origin IN ('explicit','user_assertion') AND mr.kind IN ('created','superseded','matched'))";

#[derive(Clone, Serialize)]
pub struct Record {
    pub id: i64,
    workspace_id: Option<i64>,
    pub body: String,
    pub pinned: bool,
    provenance: String,
    updated_at: String,
    category: String,
    created_at: String,
    importance: i64,
    verification: String,
    topic: String,
    source: String,
    recall_enabled: bool,
    pub user_statement: bool,
    related: Vec<i64>,
    conflicts: Vec<i64>,
    #[serde(skip)]
    pub method: &'static str,
}

#[derive(Deserialize)]
#[serde(default)]
pub struct Details {
    pub category: String,
    pub importance: i64,
    pub verification: String,
    pub topic: String,
    pub source: String,
    pub related: Vec<i64>,
}

impl Default for Details {
    fn default() -> Self {
        Self {
            category: "note".into(),
            importance: 3,
            verification: "unverified".into(),
            topic: String::new(),
            source: String::new(),
            related: Vec::new(),
        }
    }
}

fn record(row: &Row<'_>) -> rusqlite::Result<Record> {
    Ok(Record {
        id: row.get(0)?,
        workspace_id: row.get(1)?,
        body: row.get(2)?,
        pinned: row.get(3)?,
        provenance: row.get(4)?,
        updated_at: row.get(5)?,
        category: row.get(6)?,
        created_at: row.get(7)?,
        importance: row.get(8)?,
        verification: row.get(9)?,
        topic: row.get(10)?,
        source: row.get(11)?,
        recall_enabled: row.get(12)?,
        user_statement: row.get(13)?,
        related: Vec::new(),
        conflicts: Vec::new(),
        method: "stored",
    })
}

fn words(text: &str) -> Option<String> {
    let mut seen = BTreeSet::new();
    let terms = text
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|word| (3..=60).contains(&word.len()))
        .map(str::to_lowercase)
        .filter(|word| {
            !matches!(
                word.as_str(),
                "the"
                    | "and"
                    | "this"
                    | "that"
                    | "with"
                    | "for"
                    | "can"
                    | "you"
                    | "que"
                    | "para"
                    | "con"
                    | "los"
                    | "las"
                    | "una"
            )
        })
        .filter(|word| seen.insert(word.clone()))
        .take(24)
        .map(|word| format!("\"{word}\""))
        .collect::<Vec<_>>();
    (!terms.is_empty()).then(|| terms.join(" OR "))
}

fn query(
    db: &Connection,
    sql_text: &str,
    parameters: impl rusqlite::Params,
) -> Result<Vec<Record>> {
    let mut statement = db.prepare(sql_text).map_err(sql)?;
    let rows = statement.query_map(parameters, record).map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

pub fn list(db: &Database, scope: Option<i64>, search: &str) -> Result<Vec<Record>> {
    let connection = db.lock()?;
    if search.len() > 500 {
        return Err("Search is too long.".into());
    }
    let term = words(search);
    if !search.trim().is_empty() && term.is_none() {
        return Ok(Vec::new());
    }
    let mut records = query(
        &connection,
        &format!(
            "SELECT {COLUMNS} FROM memory m WHERE m.workspace_id IS ?1
        AND (?2 IS NULL OR m.id IN (SELECT rowid FROM memory_search WHERE memory_search MATCH ?2))
        ORDER BY m.pinned DESC, m.importance DESC, m.updated_at DESC, m.id DESC LIMIT 200"
        ),
        params![scope, term],
    )?;
    for row in &mut records {
        row.related = ids(
            &connection,
            "SELECT related_id FROM memory_relations WHERE memory_id=?1 ORDER BY related_id",
            [row.id],
        )?;
        if !row.topic.is_empty() {
            row.conflicts = ids(&connection, "SELECT id FROM memory WHERE workspace_id IS ?1 AND category=?2 AND topic=?3 AND id<>?4 ORDER BY id",
                params![scope,row.category,row.topic,row.id])?;
        }
    }
    Ok(records)
}

fn ids(db: &Connection, text: &str, args: impl rusqlite::Params) -> Result<Vec<i64>> {
    let mut statement = db.prepare(text).map_err(sql)?;
    let rows = statement.query_map(args, |r| r.get(0)).map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

#[cfg(test)]
pub fn save(
    db: &Database,
    scope: Option<i64>,
    id: Option<i64>,
    body: &str,
    pinned: bool,
) -> Result<()> {
    let mut connection = db.lock()?;
    let transaction = connection.transaction().map_err(sql)?;
    upsert(&transaction, scope, id, body, pinned, &Details::default())?;
    transaction.commit().map_err(sql)
}

pub fn upsert(
    db: &Connection,
    scope: Option<i64>,
    id: Option<i64>,
    body: &str,
    pinned: bool,
    details: &Details,
) -> Result<()> {
    let body = body.trim();
    let topic = normalize(&details.topic);
    let source = details.source.trim();
    if crate::automatic_memory::sensitive(body)
        || crate::automatic_memory::sensitive(source)
        || crate::automatic_memory::sensitive(&topic)
    {
        return Err(
            "Possible credential material. Use secure credential storage instead of memory.".into(),
        );
    }
    if body.is_empty()
        || body.len() > 12_000
        || source.len() > 512
        || topic.len() > 120
        || details.related.len() > 32
        || !(1..=5).contains(&details.importance)
        || !matches!(
            details.verification.as_str(),
            "unverified" | "verified" | "disputed"
        )
        || !matches!(
            details.category.as_str(),
            "note"
                | "objective"
                | "requirement"
                | "decision"
                | "stack"
                | "file"
                | "feature"
                | "bug"
                | "task"
                | "milestone"
                | "preference"
                | "instruction"
                | "convention"
                | "identity"
        )
    {
        return Err("Invalid memory content or metadata.".into());
    }
    let fingerprint = normalized_digest(body);
    let duplicate: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM memory WHERE workspace_id IS ?1
        AND normalized_digest=?2 AND id IS NOT ?3)",
            params![scope, fingerprint, id],
            |r| r.get(0),
        )
        .map_err(sql)?;
    if duplicate {
        return Err("A matching record already exists in this scope.".into());
    }
    for related in &details.related {
        let same_scope: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM memory WHERE id=?1 AND workspace_id IS ?2)",
                params![related, scope],
                |r| r.get(0),
            )
            .map_err(sql)?;
        if !same_scope || Some(*related) == id {
            return Err("Related records must exist in the same scope.".into());
        }
    }
    let id = match id {
        Some(id) => {
            if db.execute("UPDATE memory SET body=?1,pinned=?2,category=?3,importance=?4,verification=?5,topic=?6,source=?7,
                normalized_digest=?10,updated_at=CURRENT_TIMESTAMP WHERE id=?8 AND workspace_id IS ?9",
                params![body,pinned,details.category,details.importance,details.verification,topic,source,id,scope,fingerprint]).map_err(sql)? != 1 {
                return Err("Memory record not found.".into());
            }
            id
        }
        None => {
            db.execute("INSERT INTO memory(id,workspace_id,body,pinned,category,importance,verification,topic,source,created_at,normalized_digest)
                VALUES(max(coalesce((SELECT max(id) FROM memory),0),coalesce((SELECT max(id) FROM retired_memory_ids),0))+1,?1,?2,?3,?4,?5,?6,?7,?8,CURRENT_TIMESTAMP,?9)",
                params![scope,body,pinned,details.category,details.importance,details.verification,topic,source,fingerprint]).map_err(sql)?;
            db.last_insert_rowid()
        }
    };
    db.execute("DELETE FROM memory_relations WHERE memory_id=?1", [id])
        .map_err(sql)?;
    for related in &details.related {
        db.execute(
            "INSERT OR IGNORE INTO memory_relations(memory_id,related_id) VALUES(?1,?2)",
            params![id, related],
        )
        .map_err(sql)?;
    }
    Ok(())
}

fn normalize(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub fn normalized_digest(text: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    crate::integrity::digest(normalize(&text.nfkc().collect::<String>()))
}

#[derive(Serialize)]
pub struct Revision {
    id: i64,
    body: String,
    source: String,
    provenance: String,
    verification: String,
    pinned: bool,
    archived_at: String,
}

pub fn revisions(db: &Database, scope: Option<i64>, id: i64) -> Result<Vec<Revision>> {
    let db = db.lock()?;
    let mut query=db.prepare("SELECT r.id,r.body,r.source,r.provenance,r.verification,r.pinned,r.archived_at
        FROM memory_revisions r JOIN memory m ON m.id=r.memory_id WHERE m.id=?1 AND m.workspace_id IS ?2
        ORDER BY r.id DESC LIMIT 50").map_err(sql)?;
    let rows = query
        .query_map(params![id, scope], |r| {
            Ok(Revision {
                id: r.get(0)?,
                body: r.get(1)?,
                source: r.get(2)?,
                provenance: r.get(3)?,
                verification: r.get(4)?,
                pinned: r.get(5)?,
                archived_at: r.get(6)?,
            })
        })
        .map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

pub fn delete(db: &Database, scope: Option<i64>, id: i64) -> Result<()> {
    if db
        .lock()?
        .execute(
            "DELETE FROM memory WHERE id=?1 AND workspace_id IS ?2",
            params![id, scope],
        )
        .map_err(sql)?
        != 1
    {
        return Err("Memory record not found in the selected scope.".into());
    }
    Ok(())
}

#[derive(Serialize)]
pub struct Receipt {
    id: String,
    conversation_id: Option<i64>,
    message_id: Option<i64>,
    kind: String,
    origin: String,
    created_at: String,
}

pub fn receipts(db: &Database, id: i64) -> Result<Vec<Receipt>> {
    let connection = db.lock()?;
    let mut statement = connection
        .prepare(
            "SELECT id,conversation_id,message_id,kind,origin,created_at
        FROM memory_receipts WHERE memory_id=?1 ORDER BY rowid DESC LIMIT 50",
        )
        .map_err(sql)?;
    let rows = statement
        .query_map([id], |r| {
            Ok(Receipt {
                id: r.get(0)?,
                conversation_id: r.get(1)?,
                message_id: r.get(2)?,
                kind: r.get(3)?,
                origin: r.get(4)?,
                created_at: r.get(5)?,
            })
        })
        .map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

pub fn set_recall(db: &Database, scope: Option<i64>, id: i64, allowed: bool) -> Result<()> {
    if db.lock()?.execute("UPDATE memory SET recall_enabled=?1, updated_at=CURRENT_TIMESTAMP WHERE id=?2 AND workspace_id IS ?3",
       params![allowed,id,scope]).map_err(sql)? != 1 {
        return Err("Memory record not found.".into());
    }
    Ok(())
}

fn disclosure_words(value: &str) -> Vec<String> {
    crate::automatic_memory::privacy_fold(value)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

fn disclosure_anchors(words: &[String]) -> BTreeSet<&str> {
    words
        .iter()
        .map(String::as_str)
        .filter(|word| {
            word.chars().count() >= 4
                && !matches!(
                    *word,
                    "about"
                        | "always"
                        | "before"
                        | "color"
                        | "colour"
                        | "creator"
                        | "favorite"
                        | "fictional"
                        | "founder"
                        | "goal"
                        | "goals"
                        | "long"
                        | "personal"
                        | "please"
                        | "prefer"
                        | "preference"
                        | "private"
                        | "project"
                        | "remember"
                        | "standing"
                        | "that"
                        | "their"
                        | "them"
                        | "this"
                        | "term"
                        | "user"
                        | "usual"
                        | "with"
                        | "would"
                        | "which"
                        | "ahora"
                        | "antes"
                        | "creador"
                        | "creadora"
                        | "favorito"
                        | "favorita"
                        | "ficticio"
                        | "ficticia"
                        | "fundador"
                        | "fundadora"
                        | "meta"
                        | "prefiero"
                        | "preferencia"
                        | "privado"
                        | "privada"
                        | "proyecto"
                        | "quien"
                        | "recuerda"
                        | "sobre"
                        | "siempre"
                        | "tono"
                        | "usuario"
                )
        })
        .collect()
}

/// Tool arguments are user-reviewed and receive no automatic memory injection.
/// Reject recognizable private facts even when repackaged in the outgoing JSON.
pub fn validate_external_arguments(db: &Connection, args: &serde_json::Value) -> Result<()> {
    fn parts(value: &serde_json::Value, output: &mut Vec<Vec<String>>) {
        match value {
            serde_json::Value::String(value) => output.push(disclosure_words(value)),
            serde_json::Value::Number(value) => {
                output.push(disclosure_words(&value.to_string()));
            }
            serde_json::Value::Array(values) => {
                values.iter().for_each(|value| parts(value, output))
            }
            serde_json::Value::Object(values) => {
                for (key, value) in values {
                    output.push(disclosure_words(key));
                    parts(value, output);
                }
            }
            _ => {}
        }
    }
    let mut arguments = Vec::new();
    parts(args, &mut arguments);
    if arguments.is_empty() {
        return Ok(());
    }
    let argument_words: BTreeSet<&str> = arguments.iter().flatten().map(String::as_str).collect();
    let talks_about_color = [
        "color",
        "colour",
        "hue",
        "shade",
        "favorite",
        "preference",
        "favorito",
        "favorita",
        "preferencia",
        "tono",
    ]
    .iter()
    .any(|word| argument_words.contains(word));
    let mut query = db
        .prepare(
            "SELECT body,category,topic FROM memory m WHERE workspace_id IS NULL OR recall_enabled=0
        OR EXISTS(SELECT 1 FROM memory_receipts a WHERE a.memory_id=m.id)
      UNION ALL SELECT r.body,r.category,r.topic FROM memory_revisions r JOIN memory m ON m.id=r.memory_id
        WHERE m.workspace_id IS NULL OR m.recall_enabled=0 OR EXISTS(SELECT 1 FROM memory_receipts a WHERE a.memory_id=m.id)",
        )
        .map_err(sql)?;
    let mut rows = query.query([]).map_err(sql)?;
    while let Some(row) = rows.next().map_err(sql)? {
        let body = disclosure_words(&row.get::<_, String>(0).map_err(sql)?);
        if body.is_empty() {
            continue;
        }
        let category: String = row.get(1).map_err(sql)?;
        let topic: String = row.get(2).map_err(sql)?;
        let literal_length: usize = body.iter().map(String::len).sum();
        let anchors = disclosure_anchors(&body);
        let shared = anchors.intersection(&argument_words).count();
        let recognizable_identity =
            category == "identity" && !anchors.is_empty() && shared == anchors.len();
        let recognizable_paraphrase =
            anchors.len() >= 2 && shared >= (anchors.len() * 2).div_ceil(3).max(2);
        let recognizable_color = talks_about_color
            && topic == "preferred-color"
            && body
                .iter()
                .filter_map(|word| crate::automatic_memory::basic_color(word))
                .any(|color| {
                    argument_words
                        .iter()
                        .any(|word| crate::automatic_memory::basic_color(word) == Some(color))
                });
        if recognizable_identity
            || recognizable_paraphrase
            || recognizable_color
            || arguments.iter().any(|part| {
                part == &body
                    || (literal_length >= 8
                        && part
                            .windows(body.len())
                            .any(|window| window == body.as_slice()))
            })
        {
            return Err("Saved personal or restricted memory requires a separately authorized disclosure. This tool does not support it.".into());
        }
    }
    Ok(())
}

pub fn retrieve(
    db: &Connection,
    workspace: Option<i64>,
    prompt: &str,
    semantic: &[(i64, String)],
) -> Result<Vec<Record>> {
    let pins = crate::db::enabled(db, "include_pins")?;
    let relevance =
        crate::db::enabled(db, "retrieve_memory")? || crate::automatic_memory::enabled(db)?;
    let term = if relevance { words(prompt) } else { None };
    let mut selected = Vec::new();
    if pins {
        selected = query(db,&format!("SELECT {COLUMNS} FROM memory m WHERE m.pinned=1 AND m.recall_enabled=1
             AND (m.workspace_id IS ?1 OR (m.workspace_id IS NULL AND NOT EXISTS(
                 SELECT 1 FROM memory_receipts a WHERE a.memory_id=m.id))) AND m.verification<>'disputed'
             AND (m.topic='' OR NOT EXISTS(SELECT 1 FROM memory x WHERE x.workspace_id IS m.workspace_id
                AND x.category=m.category AND x.topic=m.topic AND x.id<>m.id AND x.verification<>'disputed'))
             ORDER BY m.importance DESC, m.workspace_id IS NOT NULL DESC,m.updated_at DESC,m.id DESC LIMIT 16"), [workspace])?;
        for item in &mut selected {
            item.method = "pin";
        }
    }
    if relevance && workspace.is_some() {
        let critical=query(db,&format!("SELECT {COLUMNS} FROM memory m WHERE m.workspace_id IS ?1 AND m.category='requirement' AND m.recall_enabled=1
            AND m.verification='verified' AND m.importance>=4 AND (?2 OR m.pinned=0)
            AND (m.topic='' OR NOT EXISTS(SELECT 1 FROM memory x WHERE x.workspace_id IS m.workspace_id AND x.category=m.category
                AND x.topic=m.topic AND x.id<>m.id AND x.verification<>'disputed'))
            ORDER BY m.importance DESC,m.updated_at DESC,m.id DESC LIMIT 8"), params![workspace,pins])?;
        for mut item in critical {
            if selected.iter().any(|row| row.id == item.id) {
                continue;
            }
            item.method = "requirement";
            selected.push(item);
        }
    }
    if relevance
        && workspace.is_none()
        && prompt
            .split(|c: char| !c.is_alphabetic())
            .map(str::to_lowercase)
            .any(|word| matches!(word.as_str(), "color" | "colour" | "colores"))
    {
        let records = query(
            db,
            &format!(
                "SELECT {COLUMNS} FROM memory m WHERE m.workspace_id IS NULL
            AND m.topic='preferred-color' AND m.recall_enabled=1 AND m.verification<>'disputed'
            AND (SELECT count(*) FROM memory x WHERE x.workspace_id IS NULL AND x.topic=m.topic
                AND x.verification<>'disputed')=1"
            ),
            [],
        )?;
        for mut record in records {
            if selected.iter().all(|entry| entry.id != record.id) {
                record.method = "fts";
                selected.push(record);
            }
        }
    }
    if let Some(term) = term {
        let matches = query(db,&format!("SELECT {COLUMNS} FROM memory_search f JOIN memory m ON m.id=f.rowid
            WHERE memory_search MATCH ?1 AND m.workspace_id IS ?2 AND m.pinned=0 AND m.recall_enabled=1 AND m.verification<>'disputed'
              AND (m.topic='' OR NOT EXISTS(SELECT 1 FROM memory x WHERE x.workspace_id IS m.workspace_id
                AND x.category=m.category AND x.topic=m.topic AND x.id<>m.id AND x.verification<>'disputed'))
            ORDER BY bm25(memory_search) - 0.002*m.importance - 0.002*(m.verification='verified')
                - 0.001*(m.updated_at>=datetime('now','-14 days')), m.updated_at DESC, m.id DESC LIMIT 12"),
            params![term,workspace])?;
        for mut row in matches {
            row.method = "fts";
            if selected.iter().all(|entry| entry.id != row.id) {
                selected.push(row);
            }
        }
    }
    if relevance {
        for (id, hash) in semantic {
            if selected.iter().any(|entry| entry.id == *id) {
                continue;
            }
            let mut matches=query(db,&format!("SELECT {COLUMNS} FROM memory m WHERE id=?1 AND workspace_id IS ?2
              AND pinned=0 AND recall_enabled=1 AND verification<>'disputed'
              AND (m.topic='' OR NOT EXISTS(SELECT 1 FROM memory x WHERE x.workspace_id IS m.workspace_id
                AND x.category=m.category AND x.topic=m.topic AND x.id<>m.id AND x.verification<>'disputed'))"),params![id,workspace])?;
            if let Some(mut item) = matches
                .pop()
                .filter(|item| crate::integrity::digest(&item.body) == *hash)
            {
                item.method = "semantic";
                let insert_at = selected
                    .iter()
                    .position(|item| item.method == "fts")
                    .unwrap_or(selected.len());
                selected.insert(insert_at, item);
            }
        }
    }
    Ok(selected)
}

#[derive(Deserialize, Serialize)]
struct PortableRecord {
    body: String,
    pinned: bool,
    category: String,
    importance: i64,
    topic: String,
}

#[derive(Deserialize, Serialize)]
struct ProjectExport {
    format: String,
    records: Vec<PortableRecord>,
}

fn check_portable(text: &str) -> Result<()> {
    let lower = text.to_ascii_lowercase();
    if [
        "-----begin ",
        "bearer ",
        "api_key",
        "apikey",
        "api key:",
        "api-key:",
        "api key=",
        "api-key=",
        "sk-",
        "sk_",
        "password:",
        "password=",
        "token=",
        "token:",
        "ghp_",
        "github_pat_",
        "xoxb-",
        "akia",
    ]
    .into_iter()
    .any(|pattern| lower.contains(pattern))
    {
        return Err("A memory appears to contain credentials. Remove the sensitive content before transferring it.".into());
    }
    Ok(())
}

pub fn export_project(
    db: &Database,
    folder: &std::path::Path,
    scope: i64,
) -> Result<std::path::PathBuf> {
    let connection = db.lock()?;
    let records = query(
        &connection,
        &format!("SELECT {COLUMNS} FROM memory m WHERE workspace_id=?1 AND recall_enabled=1 AND verification<>'disputed' AND NOT EXISTS(SELECT 1 FROM memory_receipts a WHERE a.memory_id=m.id) ORDER BY id LIMIT 5001"),
        [scope],
    )?;
    if records.is_empty() || records.len() > 5000 {
        return Err("A project export needs 1–5000 memory records.".into());
    }
    let mut portable = Vec::new();
    for record in records {
        check_portable(&record.body)?;
        check_portable(&record.topic)?;
        portable.push(PortableRecord {
            body: record.body,
            pinned: record.pinned,
            category: record.category,
            importance: record.importance,
            topic: record.topic,
        });
    }
    let bytes = serde_json::to_vec_pretty(&ProjectExport {
        format: "continuum-memory-v1".into(),
        records: portable,
    })
    .map_err(|_| "Could not encode project export.")?;
    if bytes.len() > 16 * 1024 * 1024 {
        return Err("Project export exceeds 16 MiB.".into());
    }
    std::fs::create_dir_all(folder).map_err(|_| "Cannot create exports directory.")?;
    let mut temporary =
        tempfile::NamedTempFile::new_in(folder).map_err(|_| "Cannot create export.")?;
    use std::io::Write;
    temporary
        .write_all(&bytes)
        .map_err(|_| "Cannot write export.")?;
    temporary
        .as_file()
        .sync_all()
        .map_err(|_| "Cannot flush export.")?;
    let path = folder.join(format!("project-memory-{}.json", uuid::Uuid::new_v4()));
    temporary
        .persist_noclobber(&path)
        .map_err(|_| "Cannot publish export.")?;
    Ok(path)
}

pub fn import_project(db: &Database, scope: i64, path: &std::path::Path) -> Result<usize> {
    use std::io::Read;
    if !std::fs::symlink_metadata(path)
        .is_ok_and(|info| info.is_file() && info.len() <= 16 * 1024 * 1024)
    {
        return Err("Select a regular project export file up to 16 MiB.".into());
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(|_| "Cannot open project export.")?
        .take(16 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Cannot read project export.")?;
    if bytes.len() > 16 * 1024 * 1024 {
        return Err("Project export exceeds 16 MiB.".into());
    }
    let project: ProjectExport =
        serde_json::from_slice(&bytes).map_err(|_| "Invalid project export file.")?;
    if project.format != "continuum-memory-v1"
        || project.records.is_empty()
        || project.records.len() > 5000
    {
        return Err("Unsupported project export format or size.".into());
    }
    let mut connection = db.lock()?;
    let transaction = connection.transaction().map_err(sql)?;
    for item in &project.records {
        check_portable(&item.body)?;
        check_portable(&item.topic)?;
        let details = Details {
            category: item.category.clone(),
            importance: item.importance,
            topic: item.topic.clone(),
            source: "Portable project import".into(),
            ..Details::default()
        };
        upsert(&transaction, Some(scope), None, &item.body, false, &details)?;
        transaction
            .execute(
                "UPDATE memory SET provenance='import' WHERE id=?1",
                [transaction.last_insert_rowid()],
            )
            .map_err(sql)?;
    }
    transaction.commit().map_err(sql)?;
    Ok(project.records.len())
}

pub fn retention(db: &Database, scope: Option<i64>, days: u32, apply: bool) -> Result<usize> {
    if !(1..=3650).contains(&days) {
        return Err("Choose 1–3650 days.".into());
    }
    let modifier = format!("-{days} days");
    let connection = db.lock()?;
    let criteria="workspace_id IS ?1 AND pinned=0 AND recall_enabled=1 AND verification='unverified' AND updated_at<datetime('now',?2)";
    if apply {
        connection
            .execute(
                &format!("DELETE FROM memory WHERE {criteria}"),
                params![scope, modifier],
            )
            .map_err(sql)
    } else {
        connection
            .query_row(
                &format!("SELECT count(*) FROM memory WHERE {criteria}"),
                params![scope, modifier],
                |r| r.get(0),
            )
            .map_err(sql)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn search_index_tracks_updates_deletions_and_scope() {
        let db = Database::open(Path::new(":memory:")).unwrap();
        db.lock()
            .unwrap()
            .execute(
                "INSERT INTO workspaces(name,root) VALUES('test','/example')",
                [],
            )
            .unwrap();
        save(&db, Some(1), None, "Architecture notes", true).unwrap();
        assert!(list(&db, None, "Architecture").unwrap().is_empty());
        assert_eq!(list(&db, Some(1), "Architecture").unwrap().len(), 1);
        save(&db, Some(1), Some(1), "Deployment notes", true).unwrap();
        assert!(list(&db, Some(1), "Architecture").unwrap().is_empty());
        assert_eq!(list(&db, Some(1), "Deployment").unwrap().len(), 1);
        delete(&db, Some(1), 1).unwrap();
        assert!(list(&db, Some(1), "Deployment").unwrap().is_empty());
    }

    #[test]
    fn revisions_preserve_sources_and_deleted_ids_are_not_reused() {
        let db = Database::open(Path::new(":memory:")).unwrap();
        {
            let connection = db.lock().unwrap();
            connection
                .execute(
                    "INSERT INTO workspaces(name,root) VALUES('a','/a'),('b','/b')",
                    [],
                )
                .unwrap();
            let details = Details {
                source: "Manual approval".into(),
                verification: "verified".into(),
                ..Default::default()
            };
            upsert(&connection, Some(1), None, "Ａ café", true, &details).unwrap();
            assert!(upsert(
                &connection,
                Some(1),
                None,
                "a café",
                false,
                &Details::default()
            )
            .is_err());
            upsert(
                &connection,
                Some(2),
                None,
                "Other workspace",
                false,
                &Details::default(),
            )
            .unwrap();
            assert!(connection
                .execute("INSERT INTO memory_relations VALUES(1,2)", [])
                .is_err());
            upsert(
                &connection,
                Some(1),
                Some(1),
                "Updated user requirement",
                false,
                &details,
            )
            .unwrap();
        }
        let versions = revisions(&db, Some(1), 1).unwrap();
        assert_eq!(versions[0].source, "Manual approval");
        assert_eq!(versions[0].body, "Ａ café");
        assert!(versions[0].pinned);
        assert!(revisions(&db, Some(2), 1).unwrap().is_empty());
        delete(&db, Some(1), 1).unwrap();
        delete(&db, Some(2), 2).unwrap();
        save(&db, Some(1), None, "A new record", false).unwrap();
        assert_eq!(list(&db, Some(1), "new record").unwrap()[0].id, 3);
        assert!(revisions(&db, Some(1), 1).unwrap().is_empty());
    }

    #[test]
    fn ranks_in_scope_memories_and_never_overwrites_duplicates_or_conflicts() {
        let db = Database::open(Path::new(":memory:")).unwrap();
        let db = db.lock().unwrap();
        db.execute_batch(
            "INSERT INTO workspaces(name,root) VALUES('one','/one'),('two','/two');
            INSERT INTO settings VALUES('include_pins','true'),('retrieve_memory','true');",
        )
        .unwrap();
        upsert(
            &db,
            None,
            None,
            "Personal pinned instruction",
            true,
            &Details::default(),
        )
        .unwrap();
        upsert(
            &db,
            Some(1),
            None,
            "SQLite migrations use WAL",
            false,
            &Details::default(),
        )
        .unwrap();
        upsert(
            &db,
            Some(2),
            None,
            "Other SQLite project",
            true,
            &Details::default(),
        )
        .unwrap();
        assert!(upsert(
            &db,
            Some(1),
            None,
            "sqlite    migrations use WAL",
            false,
            &Details::default()
        )
        .is_err());
        let topic = Details {
            topic: "engine".into(),
            verification: "verified".into(),
            ..Details::default()
        };
        upsert(&db, Some(1), None, "SQLite engine choice", false, &topic).unwrap();
        upsert(&db, Some(1), None, "SQLite engine rejected", false, &topic).unwrap();
        let selected = retrieve(&db, Some(1), "What SQLite migrations exist?", &[]).unwrap();
        assert_eq!(
            selected.iter().map(|row| row.id).collect::<Vec<_>>(),
            [1, 2]
        );
    }
}

#[cfg(test)]
mod portable_tests {
    use super::*;

    #[test]
    fn exports_project_only_and_rejects_likely_credentials() {
        let folder = tempfile::tempdir().unwrap();
        let db = Database::open(std::path::Path::new(":memory:")).unwrap();
        db.lock()
            .unwrap()
            .execute_batch("INSERT INTO workspaces(name,root) VALUES('a','/a'),('b','/b')")
            .unwrap();
        save(&db, Some(1), None, "Project notes", true).unwrap();
        save(&db, None, None, "Confidential personal note", false).unwrap();
        let path = export_project(&db, folder.path(), 1).unwrap();
        assert!(!std::fs::read_to_string(&path)
            .unwrap()
            .contains("Confidential"));
        assert_eq!(import_project(&db, 2, &path).unwrap(), 1);
        assert!(!list(&db, Some(2), "Project").unwrap()[0].pinned);
        assert!(import_project(&db, 2, &path).is_err());
        let legacy = "Bearer synthetic-token";
        assert!(save(&db, Some(1), None, legacy, false).is_err());
        db.lock()
            .unwrap()
            .execute(
                "INSERT INTO memory(workspace_id,body,normalized_digest) VALUES(1,?1,?2)",
                params![legacy, normalized_digest(legacy)],
            )
            .unwrap();
        assert!(export_project(&db, folder.path(), 1).is_err());
    }
}

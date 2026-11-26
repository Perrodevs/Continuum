//! Publish explicitly reviewed reports derived from durable execution evidence.
use super::{digest, journal, sql, Database, Result};
use crate::agent_workspace as workspace;
use rusqlite::{params, Connection};
use serde::Serialize;

#[derive(Serialize)]
pub struct Review {
    pub path: String,
    pub hash: String,
    pub binding: String,
    pub diff: String,
    body: String,
    #[serde(skip)]
    root_identity: String,
    #[serde(skip)]
    workspace: i64,
    #[serde(skip)]
    session: i64,
}

fn make_review(db: &Connection, id: &str, format: &str) -> Result<Review> {
    let id = uuid::Uuid::parse_str(id)
        .map_err(|_| "Invalid execution identity.")?
        .to_string();
    if !matches!(format, "txt" | "md" | "json") {
        return Err("Choose an approved text report format.".into());
    }
    let (workspace, session, identity, evidence) = db.query_row(
        "SELECT c.workspace_id,c.session_id,r.root_identity,c.profile,c.state,c.exit_code,c.observed_tests,
            c.finished_at,c.journal_id,substr(c.stdout,1,4096),substr(c.stderr,1,4096)
            FROM runtime_commands c JOIN agent_runs r ON r.id=c.run_id
            WHERE c.id=?1 AND c.cleanup='verified' AND c.state IN ('completed','failed')",
        [&id], |r| Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,String>(2)?,serde_json::json!({
            "execution":id, "journal":r.get::<_,String>(8)?, "profile":r.get::<_,String>(3)?,
            "state":r.get::<_,String>(4)?, "finished_utc":r.get::<_,String>(7)?,
            "exit_code":r.get::<_,Option<i32>>(5)?, "reported_tests":r.get::<_,Option<u32>>(6)?,
            "stdout_excerpt":r.get::<_,String>(9)?, "stderr_excerpt":r.get::<_,String>(10)?,
        }))),
    ).map_err(|_| "No completed execution with verified cleanup is available for review.")?;
    let access = workspace::access(db, workspace)?;
    if !access.write || access.identity != identity {
        return Err("Artifact publication requires the original workspace identity and current write permission.".into());
    }
    let root: String = db
        .query_row(
            "SELECT root FROM workspaces WHERE id=?1",
            [workspace],
            |r| r.get(0),
        )
        .map_err(sql)?;
    let target = std::path::Path::new(&root);
    if target.components().any(|component| {
        std::path::Path::new(component.as_os_str())
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("app"))
    }) || std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
        .is_some_and(|directory| target.starts_with(directory))
    {
        return Err("Report publication is unavailable inside application bundles and executable directories.".into());
    }
    // The destination is a root-level, operation-specific report, never a guest path.
    let path = format!("continuum-report-{id}.{format}");
    if workspace::text(&access.dir, &path)?.is_some() {
        return Err("A report already exists at this path. Existing files are protected.".into());
    }
    // Escaping untrusted output avoids raw HTML, Markdown directives, and terminal control bytes.
    let json =
        serde_json::to_string_pretty(&evidence).map_err(|_| "Cannot encode execution report.")?;
    let body = match format {
        "md" => format!(
            "# Execution report\n\n{}",
            json.lines()
                .map(|line| format!("    {line}\n"))
                .collect::<String>()
        ),
        _ => format!("{json}\n"),
    };
    if body.len() > 20 * 1024 || workspace::sensitive(&body) || body.contains('\0') {
        return Err("Report exceeds the text budget or contains sensitive content.".into());
    }
    let hash = digest(&body);
    let binding = digest(format!("{id}\n{format}\n{path}\n{identity}\n{hash}"));
    let diff = similar::TextDiff::from_lines("", &body)
        .unified_diff()
        .header("/dev/null", &path)
        .to_string();
    Ok(Review {
        path,
        hash,
        binding,
        diff,
        body,
        root_identity: identity,
        workspace,
        session,
    })
}

pub fn review(db: &Database, id: &str, format: &str) -> Result<Review> {
    let db = db.lock()?;
    make_review(&db, id, format)
}

pub fn publish(db: &Database, id: &str, format: &str, binding: &str) -> Result<String> {
    let mut db = db.lock()?;
    let tx = db.transaction().map_err(sql)?;
    let item = make_review(&tx, id, format)?;
    if item.binding != binding {
        return Err("Report changed since preview. Review it again.".into());
    }
    let access = workspace::access(&tx, item.workspace)?;
    if !access.write || access.identity != item.root_identity {
        return Err("Workspace permission or identity changed.".into());
    }
    let stage = workspace::stage(
        &access.dir,
        &item.path,
        None,
        &item.body,
        uuid::Uuid::new_v4(),
    )?;
    let op = journal::pending(
        &tx,
        Some(item.workspace),
        Some(item.session),
        "sandbox.artifact_publish",
        "exact_user_approval",
    )?;
    journal::start(&tx, &op)?;
    tx.execute("INSERT INTO runtime_artifacts(command_id,format,path,digest,root_identity,status,journal_id)
        VALUES(?1,?2,?3,?4,?5,'publishing',?6)",params![id,format,item.path,item.hash,item.root_identity,op]).map_err(sql)?;
    tx.commit().map_err(sql)?;

    let result = stage.publish(None, &item.hash);
    let tx = db.transaction().map_err(sql)?;
    let status = if result.is_ok() {
        "published"
    } else {
        "requires_review"
    };
    tx.execute(
        "UPDATE runtime_artifacts SET status=?1 WHERE journal_id=?2",
        params![status, op],
    )
    .map_err(sql)?;
    journal::finish(
        &tx,
        &op,
        if result.is_ok() {
            "completed"
        } else {
            "requires_review"
        },
        result.is_ok(),
        None,
    )?;
    tx.commit().map_err(sql)?;
    result.map(|_| item.path)
}

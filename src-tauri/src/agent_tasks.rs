use crate::{
    agent, agent_workspace as fs,
    db::{sql, Database, Result},
    integrity::digest,
    journal,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub title: String,
    pub criterion: String,
    pub priority: u8,
    pub parent_id: Option<i64>,
    pub proposal_id: Option<i64>,
    pub dependencies: Vec<i64>,
}

#[derive(Serialize)]
pub struct Task {
    id: i64,
    title: String,
    criterion: String,
    priority: u8,
    parent_id: Option<i64>,
    proposal_id: Option<i64>,
    dependencies: Vec<i64>,
    blockers: Vec<i64>,
    state: &'static str,
    evidence_journal_id: Option<String>,
    pub(crate) verification_status: Option<&'static str>,
}

fn blockers(db: &Connection, id: i64) -> Result<Vec<i64>> {
    let mut stmt = db.prepare("SELECT id FROM agent_tasks WHERE verified_at IS NULL AND (parent_id=?1 OR id IN (SELECT dependency_id FROM agent_task_edges WHERE task_id=?1)) ORDER BY id").map_err(sql)?;
    let rows = stmt.query_map([id], |row| row.get(0)).map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

pub fn list(db: &Connection, run: i64) -> Result<Vec<Task>> {
    let mut stmt = db.prepare("SELECT t.id,t.title,t.criterion,t.priority,t.parent_id,t.proposal_id,t.verified_at IS NOT NULL,CASE WHEN p.kind='command' THEN
          coalesce((SELECT CASE WHEN c.verified=1 THEN 'applied' ELSE c.state END
          FROM runtime_commands c WHERE c.proposal_id=p.id ORDER BY c.rowid DESC LIMIT 1),'pending')
          ELSE p.state END,t.evidence_journal_id
        FROM agent_tasks t LEFT JOIN agent_proposals p ON p.id=t.proposal_id WHERE t.run_id=?1 ORDER BY t.priority DESC,t.id").map_err(sql)?;
    let rows = stmt
        .query_map([run], |r| {
            Ok((
                Task {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    criterion: r.get(2)?,
                    priority: r.get(3)?,
                    parent_id: r.get(4)?,
                    proposal_id: r.get(5)?,
                    dependencies: Vec::new(),
                    blockers: Vec::new(),
                    state: "pending_verification",
                    evidence_journal_id: r.get(8)?,
                    verification_status: None,
                },
                r.get::<_, bool>(6)?,
                r.get::<_, Option<String>>(7)?,
            ))
        })
        .map_err(sql)?;
    let mut tasks = Vec::new();
    for row in rows {
        let (mut task, verified, proposal) = row.map_err(sql)?;
        let mut reqs = db.prepare("SELECT dependency_id FROM agent_task_edges WHERE task_id=?1 ORDER BY dependency_id").map_err(sql)?;
        task.dependencies = reqs
            .query_map([task.id], |r| r.get(0))
            .map_err(sql)?
            .collect::<rusqlite::Result<_>>()
            .map_err(sql)?;
        task.blockers = blockers(db, task.id)?;
        task.state = if verified {
            "completed"
        } else if !task.blockers.is_empty() {
            "blocked"
        } else {
            match proposal.as_deref() {
                Some("pending") => "pending_approval",
                Some(
                    "approved" | "applying" | "preparing" | "starting" | "running" | "stopping",
                ) => "pending_execution",
                Some("rejected" | "cancelled" | "stale") => "failed",
                Some("changes_requested" | "blocked") => "blocked",
                _ => "pending_verification",
            }
        };
        tasks.push(task);
    }
    Ok(tasks)
}

pub fn create(db: &Database, run: i64, draft: Draft) -> Result<i64> {
    let title = draft.title.trim();
    let criterion = draft.criterion.trim();
    if title.is_empty()
        || title.len() > 250
        || criterion.is_empty()
        || criterion.len() > 800
        || fs::sensitive(title)
        || fs::sensitive(criterion)
        || !(1..=5).contains(&draft.priority)
        || draft.dependencies.len() > 24
    {
        return Err("Enter a bounded task title, criterion, priority and dependencies.".into());
    }
    let mut connection = db.lock()?;
    let tx = connection.transaction().map_err(sql)?;
    let (session, workspace, _, state, _) = agent::run_scope(&tx, run)?;
    if !matches!(state.as_str(), "paused" | "awaiting_approval" | "completed") {
        return Err("This run cannot accept task changes right now.".into());
    }
    let maximum: bool = tx
        .query_row(
            "SELECT count(*) >= 40 FROM agent_tasks WHERE run_id=?1",
            [run],
            |r| r.get(0),
        )
        .map_err(sql)?;
    if maximum {
        return Err("Task limit reached.".into());
    }
    for id in draft.parent_id.iter().chain(draft.dependencies.iter()) {
        let valid:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM agent_tasks WHERE id=?1 AND run_id=?2 AND verified_at IS NULL)", params![id,run], |r|r.get(0)).map_err(sql)?;
        let exists: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM agent_tasks WHERE id=?1 AND run_id=?2)",
                params![id, run],
                |r| r.get(0),
            )
            .map_err(sql)?;
        if !exists || (draft.parent_id == Some(*id) && !valid) {
            return Err("Invalid parent or dependency for this run.".into());
        }
    }
    if let Some(proposal) = draft.proposal_id {
        let valid:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM agent_proposals WHERE id=?1 AND run_id=?2 AND ((kind='file' AND state IN ('pending','applied')) OR (kind='command' AND state='blocked')))", params![proposal,run], |r|r.get(0)).map_err(sql)?;
        if !valid || agent::changes::reserved(&tx, proposal)? {
            return Err("Choose an available file or command proposal in this run.".into());
        }
    }
    tx.execute("INSERT INTO agent_tasks(run_id,parent_id,title,criterion,priority,proposal_id) VALUES(?1,?2,?3,?4,?5,?6)", params![run,draft.parent_id,title,criterion,draft.priority,draft.proposal_id]).map_err(sql)?;
    let id = tx.last_insert_rowid();
    for dependency in draft.dependencies {
        tx.execute(
            "INSERT INTO agent_task_edges(task_id,dependency_id) VALUES(?1,?2)",
            params![id, dependency],
        )
        .map_err(sql)?;
    }
    let cycle:bool=tx.query_row("WITH RECURSIVE edges(src,dst) AS (
        SELECT task_id,dependency_id FROM agent_task_edges UNION SELECT parent_id,id FROM agent_tasks WHERE parent_id IS NOT NULL
    ), reachable(id) AS (
        SELECT dst FROM edges WHERE src=?1 UNION SELECT e.dst FROM edges e JOIN reachable r ON r.id=e.src
    ) SELECT EXISTS(SELECT 1 FROM reachable WHERE id=?1)", [id], |r|r.get(0)).map_err(sql)?;
    if cycle {
        return Err("Task dependencies would form a cycle.".into());
    }
    let op = journal::pending(
        &tx,
        Some(workspace),
        Some(session),
        "agent.task_created",
        "user_confirmed",
    )?;
    journal::start(&tx, &op)?;
    journal::finish(&tx, &op, "completed", false, None)?;
    agent::rollup(&tx, run)?;
    tx.commit().map_err(sql)?;
    Ok(id)
}

fn check_current_dependencies(db: &Connection, root: &cap_std::fs::Dir, task: i64) -> Result<()> {
    let mut statement = db
        .prepare(
            "WITH RECURSIVE required(id) AS (
        SELECT id FROM agent_tasks WHERE parent_id=?1
        UNION SELECT dependency_id FROM agent_task_edges WHERE task_id=?1
        UNION SELECT t.id FROM agent_tasks t JOIN required r ON t.parent_id=r.id
        UNION SELECT e.dependency_id FROM agent_task_edges e JOIN required r ON e.task_id=r.id
    ) SELECT t.id,t.verified_at IS NOT NULL,t.proposal_id,p.path,p.observed_hash,
        j.effect_verified IS 1 AND j.state IS 'completed',p.kind
      FROM required r JOIN agent_tasks t ON r.id=t.id
      LEFT JOIN agent_proposals p ON t.proposal_id=p.id
      LEFT JOIN operation_journal j ON t.evidence_journal_id=j.id
      ORDER BY t.id",
        )
        .map_err(sql)?;
    let rows = statement
        .query_map([task], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, bool>(1)?,
                r.get::<_, Option<i64>>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, bool>(5)?,
                r.get::<_, Option<String>>(6)?,
            ))
        })
        .map_err(sql)?;
    for row in rows {
        let (id, verified, proposal, path, hash, journal_verified, kind) = row.map_err(sql)?;
        if !verified || !journal_verified {
            return Err(format!("Dependency task #{id} has no verified evidence."));
        }
        if let Some(proposal) = proposal {
            if kind.as_deref() == Some("command") {
                crate::execution::runtime::verify_task_inputs(db, root, proposal)?;
                continue;
            }
            let (Some(path), Some(hash)) = (path, hash) else {
                return Err(format!("Dependency task #{id} has no verified file."));
            };
            if fs::text(root, &path).ok().flatten().map(digest).as_ref() != Some(&hash) {
                return Err(format!(
                    "Dependency task #{id} no longer matches its verified file. Review or replan."
                ));
            }
        }
    }
    Ok(())
}

pub fn check_proposal(db: &Connection, root: &cap_std::fs::Dir, proposal: i64) -> Result<()> {
    let task: Option<i64> = db
        .query_row(
            "SELECT id FROM agent_tasks WHERE proposal_id=?1",
            [proposal],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql)?;
    if let Some(task) = task {
        check_current_dependencies(db, root, task)?;
    }
    Ok(())
}

pub fn verify(db: &Database, id: i64) -> Result<()> {
    let mut connection = db.lock()?;
    let tx = connection.transaction().map_err(sql)?;
    let (run, proposal): (i64, Option<i64>) = tx
        .query_row(
            "SELECT run_id,proposal_id FROM agent_tasks WHERE id=?1 AND verified_at IS NULL",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(sql)?;
    let (session, workspace, identity, state, _) = agent::run_scope(&tx, run)?;
    if !matches!(state.as_str(), "awaiting_approval" | "paused" | "completed") {
        return Err("Review the run before verifying tasks.".into());
    }
    let access = fs::access(&tx, workspace)?;
    if access.identity != identity {
        return Err("Workspace identity changed.".into());
    }
    check_current_dependencies(&tx, &access.dir, id)?;
    if let Some(proposal) = proposal {
        let kind: String = tx
            .query_row(
                "SELECT kind FROM agent_proposals WHERE id=?1",
                [proposal],
                |r| r.get(0),
            )
            .map_err(sql)?;
        if kind == "command" {
            crate::execution::runtime::verify_task_inputs(&tx, &access.dir, proposal)?;
        } else {
            let (path, observed): (String, String) = tx
            .query_row(
                "SELECT path,observed_hash FROM agent_proposals WHERE id=?1 AND state='applied'",
                [proposal],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(|_| "The linked file change is not verified.")?;
            if fs::text(&access.dir, &path)?.map(digest).as_deref() != Some(&observed) {
                return Err("The linked file no longer matches its verified hash.".into());
            }
        }
    } else {
        let has_evidence:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM agent_tasks WHERE parent_id=?1 AND verified_at IS NOT NULL)",[id],|r|r.get(0)).map_err(sql)?;
        if !has_evidence {
            return Err(
                "Link verified file or execution evidence, or add verified subtasks first.".into(),
            );
        }
    }
    let report = crate::verification::report(&tx, run)?;
    let label = if report.permits_completion() {
        "Agent task evidence verified"
    } else {
        "Linked task evidence recorded; mandatory verification remains"
    };
    let checkpoint =
        crate::continuity::checkpoint(&tx, Some(session), None, label, "agent_task_verified")?;
    let op = journal::pending(
        &tx,
        Some(workspace),
        Some(session),
        "agent.task_verified",
        "user_confirmed",
    )?;
    journal::start(&tx, &op)?;
    journal::finish(&tx, &op, "completed", true, Some(checkpoint))?;
    tx.execute(
        "UPDATE agent_tasks SET verified_at=CURRENT_TIMESTAMP,evidence_journal_id=?2 WHERE id=?1",
        params![id, op],
    )
    .map_err(sql)?;
    agent::rollup(&tx, run)?;
    tx.commit().map_err(sql)
}

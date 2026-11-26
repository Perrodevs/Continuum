use super::*;
use crate::agent_tasks;
use unicode_normalization::UnicodeNormalization;

#[derive(Serialize)]
pub struct ChangeSet {
    pub id: i64,
    pub digest: String,
    pub state: String,
    pub members: Vec<Member>,
}

#[derive(Serialize)]
pub struct Member {
    pub proposal_id: i64,
    pub phase: String,
}

pub fn list(db: &Connection, run: i64) -> Result<Vec<ChangeSet>> {
    let mut query = db.prepare("SELECT id,digest,state FROM agent_change_sets WHERE run_id=?1 ORDER BY id DESC LIMIT 12").map_err(sql)?;
    let mut sets = query
        .query_map([run], |row| {
            Ok(ChangeSet {
                id: row.get(0)?,
                digest: row.get(1)?,
                state: row.get(2)?,
                members: Vec::new(),
            })
        })
        .map_err(sql)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(sql)?;
    for set in &mut sets {
        let mut query = db.prepare("SELECT proposal_id,phase FROM agent_change_members WHERE set_id=?1 ORDER BY proposal_id").map_err(sql)?;
        set.members = query
            .query_map([set.id], |row| {
                Ok(Member {
                    proposal_id: row.get(0)?,
                    phase: row.get(1)?,
                })
            })
            .map_err(sql)?
            .collect::<rusqlite::Result<_>>()
            .map_err(sql)?;
    }
    Ok(sets)
}

pub fn reserved(db: &Connection, proposal: i64) -> Result<bool> {
    db.query_row("SELECT EXISTS(SELECT 1 FROM agent_change_members m JOIN agent_change_sets s ON s.id=m.set_id WHERE m.proposal_id=?1 AND s.state IN ('approved','applying'))", [proposal], |r| r.get(0)).map_err(sql)
}

fn authorized(db: &Connection, run: i64) -> Result<(i64, i64, fs::Access)> {
    let (session, workspace, identity, state, mode) = run_scope(db, run)?;
    let access = fs::access(db, workspace)?;
    if state != "awaiting_approval" || mode != "act" || !access.write || access.identity != identity
    {
        return Err("Active Act mode and the current workspace write grant are required.".into());
    }
    Ok((session, workspace, access))
}

pub fn approve(db: &Database, run: i64, mut members: Vec<(i64, String)>) -> Result<i64> {
    members.sort_unstable_by_key(|(id, _)| *id);
    if !(2..=12).contains(&members.len()) || members.windows(2).any(|pair| pair[0].0 == pair[1].0) {
        return Err("Select two to twelve distinct file proposals.".into());
    }
    let mut connection = db.lock()?;
    let tx = connection.transaction().map_err(sql)?;
    let (_, _, access) = authorized(&tx, run)?;
    let mut paths = HashSet::new();
    for (id, expected) in &members {
        let (owner, kind, path, _, state, _, _, _, _, actual) = stored(&tx, *id)?;
        if owner != run
            || kind != "file"
            || state != "pending"
            || actual != *expected
            || reserved(&tx, *id)?
        {
            return Err("The exact pending file set is no longer available.".into());
        }
        let normalized: String = path.nfc().flat_map(char::to_lowercase).collect();
        if !paths.insert(normalized) {
            return Err("Selected paths may refer to the same file on this filesystem.".into());
        }
        agent_tasks::check_proposal(&tx, &access.dir, *id)?;
    }
    let hash = digest(json!([run, members]).to_string());
    tx.execute(
        "INSERT INTO agent_change_sets(run_id,digest,state) VALUES(?1,?2,'approved')",
        params![run, hash],
    )
    .map_err(sql)?;
    let id = tx.last_insert_rowid();
    for (proposal, hash) in members {
        tx.execute(
            "INSERT INTO agent_change_members(set_id,proposal_id,digest) VALUES (?1,?2,?3)",
            params![id, proposal, hash],
        )
        .map_err(sql)?;
    }
    tx.commit().map_err(sql)?;
    Ok(id)
}

struct FileChange {
    id: i64,
    path: String,
    before: Option<String>,
    after: String,
    after_hash: String,
}

fn files(
    db: &Connection,
    root: &cap_std::fs::Dir,
    group: i64,
    run: i64,
    checksum: &str,
) -> Result<Vec<FileChange>> {
    let mut stmt = db.prepare("SELECT proposal_id,digest FROM agent_change_members WHERE set_id=?1 ORDER BY proposal_id").map_err(sql)?;
    let members = stmt
        .query_map([group], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
        })
        .map_err(sql)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(sql)?;
    if digest(json!([run, members]).to_string()) != checksum || !(2..=12).contains(&members.len()) {
        return Err("Change set integrity check failed.".into());
    }
    members
        .into_iter()
        .map(|(id, checksum)| {
            let (owner, kind, path, _, state, _, after, before, after_hash, actual) =
                stored(db, id)?;
            if owner != run || kind != "file" || state != "pending" || actual != checksum {
                return Err("A change set member is no longer pending.".into());
            }
            agent_tasks::check_proposal(db, root, id)?;
            Ok(FileChange {
                id,
                path,
                before,
                after: after.ok_or("Missing proposed contents.")?,
                after_hash: after_hash.ok_or("Missing proposed hash.")?,
            })
        })
        .collect()
}

pub fn apply(db: &Database, group: i64, expected: &str) -> Result<()> {
    let mut connection = db.lock()?;
    let tx = connection.transaction().map_err(sql)?;
    let (run, checksum): (i64, String) = tx
        .query_row(
            "SELECT run_id,digest FROM agent_change_sets WHERE id=?1 AND state='approved'",
            [group],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(sql)?;
    if checksum != expected {
        return Err("Change set approval does not match.".into());
    }
    let (session, workspace, access) = authorized(&tx, run)?;
    let files = files(&tx, &access.dir, group, run, &checksum)?;
    let stale: Vec<_> = files
        .iter()
        .filter(|file| {
            fs::text(&access.dir, &file.path)
                .map(|text| text.map(digest))
                .ok()
                .as_ref()
                != Some(&file.before)
        })
        .collect();
    if !stale.is_empty() {
        tx.execute(
            "UPDATE agent_change_sets SET state='stale' WHERE id=?1",
            [group],
        )
        .map_err(sql)?;
        for file in stale {
            tx.execute(
                "UPDATE agent_proposals SET state='stale' WHERE id=?1",
                [file.id],
            )
            .map_err(sql)?;
        }
        rollup(&tx, run)?;
        tx.commit().map_err(sql)?;
        return Err("A file changed since review. No target files were modified.".into());
    }
    let checkpoint = continuity::checkpoint(
        &tx,
        Some(session),
        None,
        "Before agent change set",
        "agent_before_change_set",
    )?;
    let operation = journal::pending(
        &tx,
        Some(workspace),
        Some(session),
        "agent.change_set",
        "exact_change_set",
    )?;
    journal::start(&tx, &operation)?;
    tx.execute(
        "UPDATE agent_change_sets SET state='applying',journal_id=?1,checkpoint_id=?2 WHERE id=?3",
        params![operation, checkpoint, group],
    )
    .map_err(sql)?;
    tx.execute("UPDATE agent_runs SET state='executing' WHERE id=?1", [run])
        .map_err(sql)?;
    tx.commit().map_err(sql)?;

    let result = publish(&mut connection, &access.dir, group, &files);
    let tx = connection.transaction().map_err(sql)?;
    if result.is_err() {
        tx.execute(
            "UPDATE agent_change_sets SET state='requires_review' WHERE id=?1",
            [group],
        )
        .map_err(sql)?;
        tx.execute(
            "UPDATE agent_change_members SET phase='uncertain' WHERE set_id=?1 AND phase='writing'",
            [group],
        )
        .map_err(sql)?;
        tx.execute("UPDATE agent_proposals SET state='requires_review' WHERE state='applying' AND id IN (SELECT proposal_id FROM agent_change_members WHERE set_id=?1)", [group]).map_err(sql)?;
        tx.execute(
            "UPDATE agent_runs SET state='interrupted',mode='plan' WHERE id=?1",
            [run],
        )
        .map_err(sql)?;
        journal::finish(&tx, &operation, "requires_review", false, Some(checkpoint))?;
    } else {
        let checkpoint = continuity::checkpoint(
            &tx,
            Some(session),
            None,
            "Agent change set verified",
            "agent_after_change_set",
        )?;
        tx.execute(
            "UPDATE agent_change_sets SET state='applied',checkpoint_id=?1 WHERE id=?2",
            params![checkpoint, group],
        )
        .map_err(sql)?;
        tx.execute(
            "UPDATE agent_proposals SET checkpoint_id=?1 WHERE id IN
            (SELECT proposal_id FROM agent_change_members WHERE set_id=?2)",
            params![checkpoint, group],
        )
        .map_err(sql)?;
        journal::finish(&tx, &operation, "completed", true, Some(checkpoint))?;
        rollup(&tx, run)?;
    }
    tx.commit().map_err(sql)?;
    result
}

fn publish(
    db: &mut Connection,
    root: &cap_std::fs::Dir,
    group: i64,
    files: &[FileChange],
) -> Result<()> {
    let mut stages = Vec::with_capacity(files.len());
    for file in files {
        let stage_id = uuid::Uuid::new_v4();
        db.execute(
            "UPDATE agent_change_members SET stage_name=?1 WHERE set_id=?2 AND proposal_id=?3",
            params![stage_id.to_string(), group, file.id],
        )
        .map_err(sql)?;
        let staged = fs::stage(
            root,
            &file.path,
            file.before.as_deref(),
            &file.after,
            stage_id,
        )?;
        db.execute(
            "UPDATE agent_change_members SET phase='staged' WHERE set_id=?1 AND proposal_id=?2",
            params![group, file.id],
        )
        .map_err(sql)?;
        stages.push(staged);
    }
    for (file, staged) in files.iter().zip(&stages) {
        let tx = db.transaction().map_err(sql)?;
        tx.execute(
            "UPDATE agent_change_members SET phase='writing' WHERE set_id=?1 AND proposal_id=?2",
            params![group, file.id],
        )
        .map_err(sql)?;
        tx.execute(
            "UPDATE agent_proposals SET state='applying' WHERE id=?1",
            [file.id],
        )
        .map_err(sql)?;
        tx.commit().map_err(sql)?;
        let actual = staged.publish(file.before.as_deref(), &file.after_hash)?;
        let tx = db.transaction().map_err(sql)?;
        tx.execute("UPDATE agent_change_members SET phase='applied',stage_name=NULL WHERE set_id=?1 AND proposal_id=?2", params![group,file.id]).map_err(sql)?;
        tx.execute(
            "UPDATE agent_proposals SET state='applied',observed_hash=?1 WHERE id=?2",
            params![actual, file.id],
        )
        .map_err(sql)?;
        tx.commit().map_err(sql)?;
    }
    for file in files {
        if fs::text(root, &file.path)?.map(digest).as_deref() != Some(&file.after_hash) {
            return Err(
                "A published file changed during final verification. Review the set.".into(),
            );
        }
    }
    Ok(())
}

#[derive(Serialize)]
pub struct Observation {
    pub proposal_id: i64,
    pub path: String,
    pub observed: &'static str,
    pub can_reverse: bool,
    pub stage_hint: Option<String>,
}

pub fn inspect(db: &Database, id: i64, acknowledge: bool) -> Result<Vec<Observation>> {
    let mut connection = db.lock()?;
    let tx = connection.transaction().map_err(sql)?;
    let run: i64 = tx
        .query_row(
            "SELECT run_id FROM agent_change_sets WHERE id=?1 AND state='requires_review'",
            [id],
            |r| r.get(0),
        )
        .map_err(sql)?;
    let (session, workspace, identity, _, _) = run_scope(&tx, run)?;
    let access = fs::access(&tx, workspace)?;
    if access.identity != identity {
        return Err("Workspace identity changed.".into());
    }
    let members = {
        let mut query = tx.prepare("SELECT proposal_id,stage_name FROM agent_change_members WHERE set_id=?1 ORDER BY proposal_id").map_err(sql)?;
        let result = query
            .query_map([id], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?))
            })
            .map_err(sql)?;
        result.collect::<rusqlite::Result<Vec<_>>>().map_err(sql)?
    };
    let mut observations = Vec::new();
    for (proposal, stage) in members {
        let (_, _, path, _, state, _, _, before, after, _) = stored(&tx, proposal)?;
        let current = fs::text(&access.dir, &path).map(|body| body.map(digest));
        let matches_after = current.as_ref().ok() == Some(&after);
        let matches_before = current.as_ref().ok() == Some(&before);
        let observed = if matches_after {
            "matches_proposed"
        } else if matches_before {
            "matches_original"
        } else {
            "differs_or_unreadable"
        };
        if acknowledge && matches!(state.as_str(), "pending" | "requires_review") {
            tx.execute(
                "UPDATE agent_proposals SET state='stale' WHERE id=?1",
                [proposal],
            )
            .map_err(sql)?;
        }
        observations.push(Observation {
            proposal_id: proposal,
            path,
            observed,
            can_reverse: state == "applied" && matches_after && before.is_some(),
            stage_hint: stage
                .and_then(|s| uuid::Uuid::parse_str(&s).ok())
                .map(|s| format!(".continuum-agent-{s}.tmp")),
        });
    }
    if acknowledge {
        let observation = journal::pending(
            &tx,
            Some(workspace),
            Some(session),
            "agent.change_set_review",
            "user_confirmed",
        )?;
        journal::start(&tx, &observation)?;
        journal::finish(&tx, &observation, "completed", false, None)?;
        tx.execute(
            "UPDATE agent_change_sets SET state='reviewed' WHERE id=?1",
            [id],
        )
        .map_err(sql)?;
        rollup(&tx, run)?;
    }
    tx.commit().map_err(sql)?;
    Ok(observations)
}

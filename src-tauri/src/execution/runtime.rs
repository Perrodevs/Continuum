//! Exact command admission and durable evidence. The adapter accepts a single offline profile.
use super::{input, sandbox, Command};
use crate::{
    agent,
    db::{sql, Database, Result},
    integrity::digest,
    journal,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Instant,
};

pub mod artifacts;
mod profiles;

pub(crate) fn validate_operation(command: &super::Command) -> crate::db::Result<()> {
    profiles::Profile::operation(command).map(|_| ())
}
mod vm;
use profiles::Profile;

pub(super) const BACKEND: &str = "apple-virtualization-alpine-3.24.4-v1";
const ACTIVE: &str = "'preparing','starting','running','stopping'";

pub fn reconcile(db: &Connection) -> Result<()> {
    db.execute_batch(&format!("UPDATE runtime_commands SET state='revoked',finished_at=CURRENT_TIMESTAMP WHERE state='approved';
        UPDATE runtime_commands SET state='interrupted',cleanup='uncertain',finished_at=CURRENT_TIMESTAMP WHERE state IN ({ACTIVE});
        UPDATE runtime_artifacts SET status='requires_review' WHERE status='publishing';")).map_err(sql)
}

// No PID-based signals on reopen. Only a correctly scoped stop receipt allows cleanup.
fn recover_resources(db: &Database, data: &Path) -> Result<bool> {
    let db = db.lock()?;
    let mut pending = false;
    for entry in fs::read_dir(data).map_err(|_| "Cannot inspect guest scratch directories.")? {
        let entry = entry.map_err(|_| "Cannot inspect guest scratch directories.")?;
        let name = entry.file_name();
        let Some((id, suffix)) = name
            .to_str()
            .and_then(|name| name.strip_prefix("continuum-guest-"))
            .filter(|name| name.is_ascii() && name.len() > 37)
            .map(|name| (&name[..36], &name[37..]))
        else {
            continue;
        };
        if uuid::Uuid::parse_str(id).is_err()
            || suffix.is_empty()
            || !suffix.bytes().all(|byte| byte.is_ascii_alphanumeric())
            || !entry.file_type().is_ok_and(|typ| typ.is_dir())
        {
            continue;
        }
        let interrupted = db.query_row("SELECT EXISTS(SELECT 1 FROM runtime_commands WHERE id=?1 AND state IN ('interrupted','failed') AND cleanup='uncertain')", [id], |r| r.get::<_,bool>(0)).map_err(sql)?;
        if !interrupted {
            continue;
        }
        let receipt = entry.path().join("guest-stopped");
        let valid = fs::symlink_metadata(&receipt)
            .is_ok_and(|meta| meta.is_file() && meta.len() == 36)
            && fs::read_to_string(&receipt).is_ok_and(|text| text == id);
        if valid && fs::remove_dir_all(entry.path()).is_ok() {
            db.execute("UPDATE runtime_commands SET cleanup='verified' WHERE id=?1 AND cleanup='uncertain'", [id]).map_err(sql)?;
        } else {
            pending = true;
        }
    }
    Ok(!pending)
}

#[derive(Serialize)]
pub struct Status {
    available: bool,
    active: Option<String>,
    guest: &'static str,
    backend: &'static str,
    network: &'static str,
    detail: &'static str,
    profiles: Vec<ProfileStatus>,
}

#[derive(Serialize)]
struct ProfileStatus {
    #[serde(flatten)]
    info: profiles::Info,
    available: bool,
    storage_bytes: u64,
    enabled: bool,
    last_success: Option<String>,
}

#[derive(Serialize)]
pub struct Recommendation {
    project: &'static str,
    profile: Option<&'static str>,
    indicators: Vec<String>,
}

fn profile_enabled(db: &Connection, profile: Profile) -> Result<bool> {
    let stored: Option<String> = db
        .query_row(
            "SELECT value FROM settings WHERE key=?1",
            [format!("runtime_profile_{}", profile.id())],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql)?;
    Ok(stored.as_deref().is_none_or(|value| value == "enabled"))
}

pub fn set_profile(db: &Database, id: &str, enabled: bool) -> Result<()> {
    let profile = profiles::PROFILES
        .into_iter()
        .find(|item| item.id() == id)
        .ok_or("Unknown runtime profile.")?;
    let mut db = db.lock()?;
    let tx = db.transaction().map_err(sql)?;
    tx.execute("INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        params![format!("runtime_profile_{}",profile.id()),if enabled {"enabled"}else{"disabled"}]).map_err(sql)?;
    if !enabled {
        tx.execute("UPDATE runtime_commands SET state='revoked',finished_at=CURRENT_TIMESTAMP WHERE profile=?1 AND state='approved'",[id]).map_err(sql)?;
    }
    tx.commit().map_err(sql)
}

pub fn recommend(db: &Database, workspace: i64) -> Result<Vec<Recommendation>> {
    let connection = db.lock()?;
    let access = crate::agent_workspace::access(&connection, workspace)?;
    let items = crate::agent_workspace::index(&access.dir)?;
    let mut found = Vec::new();
    for (project, profile, markers) in [
        (
            "Python",
            Some("python"),
            &["pyproject.toml", "requirements.txt"][..],
        ),
        ("JavaScript", Some("node"), &["package.json"][..]),
        ("TypeScript", Some("typescript"), &["tsconfig.json"][..]),
        ("Rust", None, &["Cargo.toml", "Cargo.lock"][..]),
    ] {
        let mut indicators: Vec<_> = items
            .iter()
            .filter(|entry| !entry.directory && markers.contains(&entry.path.as_str()))
            .map(|entry| entry.path.clone())
            .collect();
        if indicators.is_empty() {
            continue;
        }
        indicators.extend(
            items
                .iter()
                .filter(|entry| matches!(entry.path.as_str(), "README.md" | "tests" | "test"))
                .map(|entry| entry.path.clone()),
        );
        found.push(Recommendation {
            project,
            profile,
            indicators,
        });
    }
    Ok(found)
}

#[derive(Clone)]
struct Active {
    id: String,
    cancel: Arc<AtomicBool>,
}

#[derive(Default)]
pub struct Manager {
    active: Mutex<Option<Active>>,
}

struct Lease<'a>(&'a Manager);
impl Drop for Lease<'_> {
    fn drop(&mut self) {
        if let Ok(mut slot) = self.0.active.lock() {
            slot.take();
        }
    }
}

#[derive(Serialize)]
pub struct Preview {
    pub binding: String,
    pub command: Command,
    pub snapshot: String,
    pub fingerprint: String,
    pub limits: sandbox::Limits,
    pub purpose: String,
    pub backend: &'static str,
    pub network: &'static str,
    pub profile: &'static str,
    pub expected_tests: Option<u32>,
}

#[derive(Serialize)]
pub struct Record {
    id: String,
    snapshot: String,
    command: Command,
    state: String,
    duration_ms: Option<u64>,
    exit_code: Option<i32>,
    stdout: String,
    stderr: String,
    truncated: bool,
    verified: bool,
    cleanup: String,
    started_at: Option<String>,
    finished_at: Option<String>,
    journal_id: Option<String>,
    diagnostic: Option<String>,
    profile: String,
    expected_tests: Option<u32>,
    observed_tests: Option<u32>,
}

pub fn history(db: &Database, session: i64) -> Result<Vec<Record>> {
    let connection = db.lock()?;
    let mut query = connection.prepare("SELECT id,snapshot,command_json,state,duration_ms,exit_code,stdout,stderr,truncated,verified,cleanup,started_at,finished_at,journal_id,diagnostic,profile,expected_tests,observed_tests
        FROM runtime_commands WHERE session_id=?1 ORDER BY rowid DESC LIMIT 10").map_err(sql)?;
    let rows = query
        .query_map([session], |r| {
            let raw: String = r.get(2)?;
            let command = serde_json::from_str(&raw).map_err(|e| {
                rusqlite::Error::FromSqlConversionFailure(
                    2,
                    rusqlite::types::Type::Text,
                    Box::new(e),
                )
            })?;
            Ok(Record {
                id: r.get(0)?,
                snapshot: r.get(1)?,
                command,
                state: r.get(3)?,
                duration_ms: r.get(4)?,
                exit_code: r.get(5)?,
                stdout: r.get(6)?,
                stderr: r.get(7)?,
                truncated: r.get(8)?,
                verified: r.get(9)?,
                cleanup: r.get(10)?,
                started_at: r.get(11)?,
                finished_at: r.get(12)?,
                journal_id: r.get(13)?,
                diagnostic: r.get(14)?,
                profile: r.get(15)?,
                expected_tests: r.get(16)?,
                observed_tests: r.get(17)?,
            })
        })
        .map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

pub fn save_evidence(db: &Database, id: &str) -> Result<()> {
    let mut db = db.lock()?;
    let tx = db.transaction().map_err(sql)?;
    let (workspace,session,profile,observed,journal_id):(i64,i64,String,Option<u32>,String)=tx.query_row(
        "SELECT c.workspace_id,c.session_id,c.profile,c.observed_tests,c.journal_id FROM runtime_commands c
         JOIN operation_journal j ON j.id=c.journal_id WHERE c.id=?1 AND c.verified=1 AND c.cleanup='verified'
         AND j.effect_verified=1 AND (c.observed_tests>=c.expected_tests OR
           json_extract(c.command_json,'$.args[0]') IN ('--check','-I','--noEmit'))",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))
    ).map_err(|_|"Only verified command evidence can be saved to project memory.")?;
    crate::agent_workspace::access(&tx, workspace)?;
    let body = match observed {
        Some(n) => format!("The {profile} guest command exited with code 0 and its test runner reported {n} passing tests. Execution {id}."),
        None => format!("The {profile} guest validation command exited with code 0. Execution {id}."),
    };
    crate::memory::upsert(
        &tx,
        Some(workspace),
        None,
        &body,
        false,
        &crate::memory::Details {
            category: "milestone".into(),
            verification: "verified".into(),
            source: format!("Operation Journal {journal_id}"),
            ..Default::default()
        },
    )?;
    let op = journal::pending(
        &tx,
        Some(workspace),
        Some(session),
        "sandbox.save_evidence",
        "user_confirmed",
    )?;
    journal::start(&tx, &op)?;
    journal::finish(&tx, &op, "completed", true, None)?;
    tx.commit().map_err(sql)
}

pub fn verify_task_inputs(db: &Connection, root: &cap_std::fs::Dir, proposal: i64) -> Result<()> {
    let (checksum, fingerprint, paths): (String, String, String) = db
        .query_row(
            "SELECT p.digest,c.fingerprint,c.paths_json FROM runtime_commands c
         JOIN agent_proposals p ON p.id=c.proposal_id
         JOIN operation_journal j ON j.id=c.journal_id
         WHERE c.proposal_id=?1 AND c.rowid=(SELECT max(latest.rowid) FROM runtime_commands latest WHERE latest.proposal_id=?1) AND c.verified=1 AND c.exit_code=0 AND c.cleanup='verified'
         AND c.state='completed' AND j.effect_verified=1
         AND (c.observed_tests>=c.expected_tests OR (c.expected_tests IS NULL AND
               (json_extract(c.command_json,'$.args[0]') IN ('--check','-I','--noEmit')))) ORDER BY c.rowid DESC LIMIT 1",
            [proposal],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(|_| "The linked command has no verified successful result.")?;
    let source = agent::command_input_source(db, proposal, &checksum)?;
    let inputs = input::capture(
        root,
        &source.command,
        &checksum,
        serde_json::from_str(&paths).map_err(|_| "Invalid stored snapshot paths.")?,
    )?;
    if inputs.manifest.fingerprint != fingerprint {
        return Err("The execution evidence no longer matches the workspace files.".into());
    }
    Ok(())
}

fn admission(
    db: &Connection,
    sandbox: &sandbox::Manager,
    id: &str,
    expected: Option<u32>,
) -> Result<(
    Preview,
    sandbox::Snapshot,
    agent::CommandInputSource,
    Profile,
)> {
    let item = sandbox.snapshot(id)?;
    let source = agent::command_input_source(db, item.proposal, &item.proposal_digest)?;
    if !source.act {
        return Err("Switch to Act to review a command for execution.".into());
    }
    let profile = Profile::validate(&source.command, &item.captured)?;
    if !profile_enabled(db, profile)? {
        return Err(
            "Enable the requested profile in Sandbox Manager before reviewing a command.".into(),
        );
    }
    let mut expected_tests = profile.missing_expected(&source.command, expected)?;
    if let Some(minimum) = expected_tests {
        let observed: Option<u32> = db
            .query_row(
                "WITH RECURSIVE prior(id) AS (
                SELECT previous_run_id FROM agent_runs WHERE id=?1
                UNION SELECT r.previous_run_id FROM agent_runs r JOIN prior p ON p.id=r.id
            ) SELECT max(c.observed_tests) FROM runtime_commands c JOIN prior p ON p.id=c.run_id
                WHERE c.command_json=?2 AND c.verified=1",
                params![
                    source.run,
                    serde_json::to_string(&source.command).map_err(|_| "Cannot encode command.")?
                ],
                |r| r.get(0),
            )
            .map_err(sql)?;
        if observed.is_some_and(|n| n > 10_000) {
            return Err(
                "The previous check exceeds the supported test count. Review this run separately."
                    .into(),
            );
        }
        expected_tests = Some(minimum.max(observed.unwrap_or(0)));
    }
    crate::agent_tasks::check_proposal(db, &source.root, item.proposal)?;
    let live = input::capture(
        &source.root,
        &source.command,
        &item.proposal_digest,
        item.captured
            .files()
            .map(|(path, _)| path.to_owned())
            .collect(),
    )?;
    if !item.captured.verify() || live.manifest.fingerprint != item.captured.manifest.fingerprint {
        return Err("Workspace inputs changed. Discard the snapshot and review again.".into());
    }
    let limits = sandbox::read_limits(db)?;
    if limits.memory_mib < profile.minimum_memory() {
        return Err(
            "Increase memory in Sandbox Manager to the minimum required by the runtime profile."
                .into(),
        );
    }
    let policy = digest(
        serde_json::to_vec(&(
            "apple-virtualization-offline-v1",
            limits,
            &live.manifest.fingerprint,
        ))
        .map_err(|_| "Cannot encode runtime policy.")?,
    );
    if policy != item.policy_digest {
        return Err("The sandbox policy changed.".into());
    }
    let binding = digest(
        serde_json::to_vec(&(
            BACKEND,
            vm::identity(profile),
            profile.id(),
            expected_tests,
            &item.id,
            item.proposal,
            &item.proposal_digest,
            &item.policy_digest,
            source.workspace,
            source.run,
        ))
        .map_err(|_| "Cannot bind runtime approval.")?,
    );
    Ok((
        Preview {
            binding,
            command: source.command.clone(),
            snapshot: id.into(),
            fingerprint: live.manifest.fingerprint,
            limits,
            purpose: source.purpose.clone(),
            backend: BACKEND,
            network: "disabled",
            profile: profile.id(),
            expected_tests,
        },
        item,
        source,
        profile,
    ))
}

pub fn preview(
    db: &Database,
    sandbox: &sandbox::Manager,
    id: &str,
    expected: Option<u32>,
) -> Result<Preview> {
    let db = db.lock()?;
    Ok(admission(&db, sandbox, id, expected)?.0)
}

pub fn approve(
    db: &Database,
    sandbox: &sandbox::Manager,
    data: &Path,
    id: &str,
    binding: &str,
    expected: Option<u32>,
) -> Result<String> {
    let mut db = db.lock()?;
    let tx = db.transaction().map_err(sql)?;
    let (preview, snapshot, source, profile) = admission(&tx, sandbox, id, expected)?;
    vm::verify_assets(data, profile)?;
    if binding != preview.binding {
        return Err("Execution approval no longer matches the preview.".into());
    }
    let operation = uuid::Uuid::new_v4().to_string();
    let json = serde_json::to_string(&preview.command)
        .map_err(|_| "Cannot encode the approved command.")?;
    if tx.execute("INSERT INTO runtime_commands(id,run_id,session_id,workspace_id,proposal_id,snapshot,binding,command_json,backend,fingerprint,paths_json,limits_json,profile,expected_tests,state,expires_at,evidence_json)
        VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,'approved',unixepoch()+120,?15) ON CONFLICT(snapshot) DO NOTHING",
        params![operation,source.run,source.session,source.workspace,snapshot.proposal,id,binding,json,BACKEND,preview.fingerprint,serde_json::to_string(&snapshot.captured.files().map(|(path,_)|path).collect::<Vec<_>>()).map_err(|_| "Cannot encode approved paths.")?,serde_json::to_string(&preview.limits).map_err(|_| "Cannot encode approved limits.")?,profile.id(),preview.expected_tests,serde_json::json!({
            "manifest":snapshot.captured.manifest,
            "toolchain":profile.info().version,
            "runtime":match profile { Profile::Python => Profile::Python.info().version, _ => Profile::Node.info().version },
            "guest":"Alpine Linux 3.24.4 ARM64"
        }).to_string()]).map_err(sql)? != 1 {
        return Err("This snapshot already has a command approval. Review a new snapshot.".into());
    }
    tx.commit().map_err(sql)?;
    Ok(operation)
}

impl Manager {
    pub fn recover(&self, db: &Database, data: &Path) -> Result<bool> {
        self.when_idle(|| recover_resources(db, data))
    }

    pub fn when_idle<T>(&self, action: impl FnOnce() -> Result<T>) -> Result<T> {
        let active = self
            .active
            .lock()
            .map_err(|_| "Runtime state unavailable.")?;
        if active.is_some() {
            return Err("Wait for the guest to stop before restoring data.".into());
        }
        action()
    }

    pub fn status(&self, db: &Database, data: &Path) -> Result<Status> {
        let active = self
            .active
            .lock()
            .map_err(|_| "Runtime state unavailable.")?
            .as_ref()
            .map(|a| a.id.clone());
        let clean = if active.is_none() {
            self.recover(db, data).unwrap_or(false)
        } else {
            true
        };
        let mut known = Vec::new();
        for profile in profiles::PROFILES {
            let last_success = db.lock().and_then(|db| {
                db.query_row("SELECT max(finished_at) FROM runtime_commands WHERE profile=?1 AND verified=1 AND state='completed'",[profile.id()],|r|r.get(0)).map_err(sql)
            }).unwrap_or(None);
            let enabled = db
                .lock()
                .and_then(|conn| profile_enabled(&conn, profile))
                .unwrap_or(false);
            let checked = vm::verify_assets(data, profile);
            known.push(ProfileStatus {
                info: profile.info(),
                available: enabled && clean && checked.is_ok(),
                enabled,
                storage_bytes: if checked.is_ok() {
                    profile.storage_bytes()
                } else {
                    0
                },
                last_success,
            });
        }
        let available = known.iter().any(|p| p.available);
        Ok(Status {
            profiles: known,
            available,
            active,
            guest: "Alpine Linux 3.24.4 ARM64",
            backend: BACKEND,
            network: "disabled",
            detail: if !clean {
                "A previous guest still needs cleanup verification."
            } else if available {
                "Boot artifacts verified. Each guest must pass isolation before running."
            } else {
                "The supported host or pinned Alpine artifacts are unavailable."
            },
        })
    }

    pub fn cancel(&self, db: &Database, id: &str) -> Result<()> {
        // Catch cancellation both before and after a worker acquires its in-process slot.
        if let Some(active) = self
            .active
            .lock()
            .map_err(|_| "Runtime state unavailable.")?
            .as_ref()
            .filter(|a| a.id == id)
        {
            active.cancel.store(true, Ordering::Release);
        }
        db.lock()?.execute("UPDATE runtime_commands SET state='cancelled',finished_at=CURRENT_TIMESTAMP WHERE id=?1 AND state='approved'", [id]).map_err(sql)?;
        Ok(())
    }

    #[cfg(test)]
    pub fn start(
        &self,
        db: &Database,
        sandbox: &sandbox::Manager,
        data: &Path,
        id: &str,
    ) -> Result<()> {
        self.start_observed(db, sandbox, data, id, |_, _| {})
    }

    pub fn start_observed(
        &self,
        db: &Database,
        sandbox: &sandbox::Manager,
        data: &Path,
        id: &str,
        observe: impl Fn(i64, &str),
    ) -> Result<()> {
        let active = Active {
            id: id.into(),
            cancel: Arc::new(AtomicBool::new(false)),
        };
        {
            let mut slot = self
                .active
                .lock()
                .map_err(|_| "Runtime state unavailable.")?;
            if slot.is_some() {
                return Err("Another guest operation is active.".into());
            }
            *slot = Some(active.clone());
        }
        let _lease = Lease(self);
        if !recover_resources(db, data)? {
            return Err("A previous guest needs cleanup verification.".into());
        }
        let (preview, snapshot, journal_id, session, profile, run) = {
            let mut db = db.lock()?;
            let tx = db.transaction().map_err(sql)?;
            let inference_active: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM intelligence_goals WHERE state='running')",
                    [],
                    |r| r.get(0),
                )
                .map_err(sql)?;
            if inference_active {
                return Err(
                    "Wait for the active Goal model inference before starting the offline guest."
                        .into(),
                );
            }
            let stored: Option<(String,String,Option<u32>)> = tx.query_row("SELECT snapshot,binding,expected_tests FROM runtime_commands WHERE id=?1 AND state='approved' AND expires_at>=unixepoch()", [id], |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional().map_err(sql)?;
            let Some((snapshot_id, binding, expected)) = stored else {
                tx.execute(
                    "UPDATE runtime_commands SET state='revoked',finished_at=CURRENT_TIMESTAMP,diagnostic='Command approval expired before execution.'
                     WHERE id=?1 AND state='approved' AND expires_at<unixepoch()",
                    [id],
                ).map_err(sql)?;
                tx.commit().map_err(sql)?;
                return Err("Approval expired, was cancelled, or was already used. Review a new input copy.".into());
            };
            let reviewed = admission(&tx, sandbox, &snapshot_id, expected).and_then(|item| {
                if item.0.binding != binding {
                    return Err("Approval binding no longer matches.".into());
                }
                Ok(item)
            });
            let (preview, snapshot, source, profile) = match reviewed {
                Ok(item) => item,
                Err(reason) => {
                    tx.execute("UPDATE runtime_commands SET state='revoked',finished_at=CURRENT_TIMESTAMP WHERE id=?1", [id]).map_err(sql)?;
                    tx.commit().map_err(sql)?;
                    return Err(reason);
                }
            };
            let op = journal::pending(
                &tx,
                Some(source.workspace),
                Some(source.session),
                "sandbox.command",
                "exact_user_approval",
            )?;
            journal::start(&tx, &op)?;
            if tx.execute("UPDATE runtime_commands SET state='preparing',journal_id=?2,started_at=CURRENT_TIMESTAMP,cleanup='pending' WHERE id=?1 AND state='approved'",params![id,op]).map_err(sql)? != 1 {
                return Err("Approval was already consumed.".into());
            }
            tx.commit().map_err(sql)?;
            (preview, snapshot, op, source.session, profile, source.run)
        };

        observe(session, "preparing");
        let began = Instant::now();
        let result = vm::execute(
            data,
            id,
            vm::Workload {
                limits: preview.limits,
                profile,
                command: &preview.command,
                captured: &snapshot.captured,
            },
            || {
                active.cancel.load(Ordering::Acquire)
                    || db
                        .lock()
                        .and_then(|db| {
                            let source = agent::command_input_source(
                                &db,
                                snapshot.proposal,
                                &snapshot.proposal_digest,
                            )?;
                            if source.act
                                && profile_enabled(&db, profile)?
                                && sandbox.snapshot(&snapshot.id).is_ok()
                            {
                                Ok(())
                            } else {
                                Err("Execution scope was revoked.".into())
                            }
                        })
                        .is_err()
            },
            |evidence| store_progress(db, id, evidence),
        );
        let mut db = db.lock()?;
        let tx = db.transaction().map_err(sql)?;
        let (stdout, stderr, truncated): (String, String, bool) = tx
            .query_row(
                "SELECT stdout,stderr,truncated FROM runtime_commands WHERE id=?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .map_err(sql)?;
        let observed = preview.expected_tests.and_then(|_| {
            profile.observed_tests(
                &stdout,
                &stderr,
                preview.command.args.last().map(String::as_str),
            )
        });
        let missing = preview
            .expected_tests
            .is_some_and(|expected| truncated || observed.is_none_or(|count| count < expected));
        let state = if result.state() == "completed" && missing {
            "failed"
        } else {
            result.state()
        };
        let verified = state == "completed";
        let diagnostic = if missing && result.state() == "completed" {
            Some("The command exited successfully but did not report the required passing tests in complete output.".into())
        } else {
            result.diagnostic
        };
        tx.execute("UPDATE runtime_commands SET state=?2,exit_code=?3,verified=?4,cleanup=?5,duration_ms=?6,diagnostic=?7,observed_tests=?8,finished_at=CURRENT_TIMESTAMP WHERE id=?1 AND state IN ('preparing','starting','running','stopping')",
            params![id,state,result.exit_code,verified,result.cleanup,began.elapsed().as_millis().min(u64::MAX as u128) as u64,diagnostic,observed]).map_err(sql)?;
        let journal_state = match state {
            "completed" => "completed",
            "cancelled" => "cancelled",
            "interrupted" => "requires_review",
            _ => "failed",
        };
        let checkpoint = if verified {
            Some(crate::continuity::checkpoint(
                &tx,
                Some(session),
                None,
                "Guest command verified",
                "sandbox.command",
            )?)
        } else {
            None
        };
        journal::finish(&tx, &journal_id, journal_state, verified, checkpoint)?;
        let (_, _, _, agent_state, _) = agent::run_scope(&tx, run)?;
        if matches!(
            agent_state.as_str(),
            "awaiting_approval" | "paused" | "completed"
        ) {
            agent::rollup(&tx, run)?;
        }
        tx.commit().map_err(sql)?;
        drop(db);
        observe(session, state);
        Ok(())
    }
}

fn store_progress(db: &Database, id: &str, evidence: &vm::Progress) -> Result<()> {
    db.lock()?.execute("UPDATE runtime_commands SET state=?2,stdout=?3,stderr=?4,truncated=?5 WHERE id=?1 AND state IN ('preparing','starting','running','stopping')",
        params![id,evidence.phase,evidence.stdout,evidence.stderr,evidence.truncated]).map_err(sql)?;
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Event {
    id: String,
    kind: String,
    data: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expired_approval_is_retired_without_a_guest_or_journal_entry() {
        let scratch = tempfile::tempdir().unwrap();
        let db = Database::open(&scratch.path().join("state.sqlite3")).unwrap();
        db.lock().unwrap().execute("INSERT INTO runtime_commands(id,snapshot,binding,fingerprint,paths_json,limits_json,command_json,backend,state,expires_at)
            VALUES('expired','snapshot','binding','hash','[]','{}','{}',?1,'approved',0)", [BACKEND]).unwrap();
        let manager = Manager::default();
        let sandbox = sandbox::Manager::default();
        for _ in 0..2 {
            assert!(manager
                .start(&db, &sandbox, scratch.path(), "expired")
                .unwrap_err()
                .contains("Approval expired"));
        }
        let record = db.lock().unwrap().query_row(
            "SELECT state,diagnostic,finished_at IS NOT NULL,journal_id IS NULL FROM runtime_commands WHERE id='expired'",
            [], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, bool>(2)?, row.get::<_, bool>(3)?)),
        ).unwrap();
        assert_eq!(
            record,
            (
                "revoked".into(),
                "Command approval expired before execution.".into(),
                true,
                true
            )
        );
    }

    #[test]
    fn interrupted_records_preserve_evidence_and_require_a_matching_cleanup_receipt() {
        let scratch = tempfile::tempdir().unwrap();
        let path = scratch.path().join("state.sqlite3");
        let db = Database::open(&path).unwrap();
        let id = uuid::Uuid::new_v4().to_string();
        {
            let conn = db.lock().unwrap();
            let op = journal::pending(&conn, None, None, "sandbox.command", "exact_user_approval")
                .unwrap();
            journal::start(&conn, &op).unwrap();
            conn.execute("INSERT INTO runtime_commands(id,snapshot,binding,fingerprint,paths_json,limits_json,command_json,backend,state,expires_at,journal_id,stdout,cleanup)
                VALUES(?1,'snapshot','binding','hash','[]','{}','{}',?2,'running',unixepoch()+120,?3,'retained','pending')",params![id,BACKEND,op]).unwrap();
        }
        drop(db);
        let workspace = scratch.path().join(format!("continuum-guest-{id}-test"));
        fs::create_dir(&workspace).unwrap();
        let db = Database::open(&path).unwrap();
        assert!(!recover_resources(&db, scratch.path()).unwrap());
        fs::write(workspace.join("guest-stopped"), "wrong operation").unwrap();
        assert!(!recover_resources(&db, scratch.path()).unwrap());
        fs::write(workspace.join("guest-stopped"), &id).unwrap();
        assert!(recover_resources(&db, scratch.path()).unwrap());
        assert!(!workspace.exists());
        let conn = db.lock().unwrap();
        let found=conn.query_row("SELECT c.state,c.stdout,c.cleanup,c.verified,j.state FROM runtime_commands c JOIN operation_journal j ON j.id=c.journal_id",[],|r| {
            Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,bool>(3)?,r.get::<_,String>(4)?))
        }).unwrap();
        assert_eq!(
            found,
            (
                "interrupted".into(),
                "retained".into(),
                "verified".into(),
                false,
                "interrupted".into()
            )
        );
    }
}

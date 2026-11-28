//! Read-only evaluation of the approved execution and file-change journals.
use crate::{
    agent, agent_workspace as fs,
    db::{sql, Database, Result},
    execution::{input, Command},
    integrity::digest,
};
use cap_std::fs::Dir;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Language {
    TypeScript,
    JavaScript,
    Python,
    Rust,
}

fn language(path: &str) -> Option<Language> {
    match path.rsplit_once('.')?.1 {
        "ts" | "mts" | "cts" | "tsx" => Some(Language::TypeScript),
        "js" | "mjs" | "cjs" | "jsx" => Some(Language::JavaScript),
        "py" => Some(Language::Python),
        "rs" => Some(Language::Rust),
        _ => None,
    }
}

fn test_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    path.split('/')
        .any(|part| matches!(part, "test" | "tests" | "__tests__"))
        || name.starts_with("test_")
        || name.contains(".test.")
        || name.contains(".spec.")
}

#[derive(Deserialize, Serialize)]
struct Receipt {
    manifest: input::Manifest,
    toolchain: String,
    runtime: String,
    guest: String,
}

#[derive(Serialize)]
pub(crate) struct Evidence {
    id: String,
    approval: String,
    journal: Option<String>,
    checkpoint: Option<i64>,
    duration_ms: Option<u64>,
    finished_at: Option<String>,
    exit_code: Option<i32>,
    receipt: Option<Receipt>,
    artifacts: Vec<String>,
}

#[derive(Serialize)]
pub(crate) struct Check {
    title: String,
    required: bool,
    command: Option<Command>,
    status: &'static str,
    diagnostics: Vec<String>,
    evidence: Option<Evidence>,
    review: Option<Review>,
}

#[derive(Serialize)]
pub(crate) struct Report {
    pub review_ready: bool,
    pub status: &'static str,
    pub checks: Vec<Check>,
}

fn check(title: impl Into<String>, required: bool, status: &'static str) -> Check {
    Check {
        title: title.into(),
        required,
        command: None,
        status,
        diagnostics: Vec::new(),
        evidence: None,
        review: None,
    }
}

impl Report {
    pub fn permits_completion(&self) -> bool {
        self.checks
            .iter()
            .all(|check| !check.required || check.status == "passed")
    }

    /// Resolve diagnostic locations only against the exact approved guest manifest.
    pub(crate) fn diagnostic_records(&self) -> Vec<serde_json::Value> {
        let mut records = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for check in self
            .checks
            .iter()
            .filter(|c| c.required && c.status == "failed")
        {
            let Some(ev) = &check.evidence else { continue };
            for line in &check.diagnostics {
                let location=line.split_once("): error TS").and_then(|(prefix,tail)|{
                    let (path,coords)=prefix.rsplit_once('(')?;
                    let (row,col)=coords.split_once(',')?;
                    let (code,_)=tail.split_once(':')?;
                    let file=ev.receipt.as_ref()?.manifest.files.iter().find(|f|f.path==path)?;
                    Some(serde_json::json!({"file":file.path,"sha256":file.sha256,"line":row.parse::<u32>().ok()?,"column":col.parse::<u32>().ok()?,"code":format!("TS{code}")}))
                });
                if location.is_none() && !line.contains("Error") && !line.contains("ERR_") {
                    continue;
                }
                let id = digest(format!("{}|{}", ev.id, line));
                if seen.insert(id.clone()) {
                    records.push(serde_json::json!({"id":id,"execution":ev.id,"command":check.command,"location":location,"observed":line}));
                    if records.len() == 8 {
                        return records;
                    }
                }
            }
        }
        records
    }
    /// Compiler output is untrusted. Admit at most four diagnostics and preserve their locations.
    pub fn correction_context(&self) -> Vec<serde_json::Value> {
        let mut seen = std::collections::HashSet::new();
        self.checks
            .iter()
            .filter(|c| c.required && c.status == "failed")
            .flat_map(|c| {
                c.diagnostics
                    .iter()
                    .filter(|line| !line.starts_with("TAP version"))
                    .map(move |line| (&c.title, line))
            })
            .filter(|(_, line)| {
                seen.insert(
                    line.split_once("): error ")
                        .map_or(line.as_str(), |(_, message)| message),
                )
            })
            .take(4)
            .map(|(title, line)| serde_json::json!({"check":title,"diagnostic":line}))
            .collect()
    }
}

fn summarize(checks: &[Check]) -> &'static str {
    let has = |status| {
        checks
            .iter()
            .any(|check| check.required && check.status == status)
    };
    if !checks.iter().any(|check| check.required) {
        "not_applicable"
    } else if has("failed") {
        "correction_required"
    } else if has("unavailable") {
        "verification_unavailable"
    } else if has("running") {
        "verification_running"
    } else if has("awaiting_approval") {
        "awaiting_approval"
    } else if checks
        .iter()
        .all(|check| !check.required || check.status == "passed")
    {
        "fully_verified"
    } else if has("passed") {
        "partially_verified"
    } else {
        "pending_verification"
    }
}

struct Execution {
    evidence: Evidence,
    state: String,
    verified: bool,
    current_approval: bool,
    fingerprint: String,
    diagnostics: Vec<String>,
}

fn diagnostics(out: &str, err: &str, explanation: Option<String>) -> Vec<String> {
    let compiler = |line: &str| {
        line.contains("): error TS") || line.starts_with("error TS") || line.contains("error TS")
    };
    let lines = err.lines().chain(out.lines());
    let targeted: Vec<_> = lines.clone().filter(|line| compiler(line)).collect();
    explanation
        .iter()
        .map(String::as_str)
        .chain(if targeted.is_empty() {
            lines.take(12).collect()
        } else {
            targeted
        })
        .filter(|line| !line.trim().is_empty() && !fs::sensitive(line))
        .take(10)
        .map(|line| line.chars().filter(|c| !c.is_control()).take(320).collect())
        .collect()
}

fn execution(db: &Connection, run: i64, proposal: i64) -> Result<Option<Execution>> {
    let found = db.query_row(
        "SELECT c.id,c.binding,c.journal_id,j.checkpoint_id,c.duration_ms,c.finished_at,c.exit_code,c.evidence_json,
            c.state,c.verified AND c.cleanup='verified' AND c.exit_code IS 0 AND j.effect_verified IS 1
                AND j.state='completed',c.expires_at>=unixepoch(),c.fingerprint,c.stdout,c.stderr,c.diagnostic
         FROM runtime_commands c LEFT JOIN operation_journal j ON j.id=c.journal_id
         WHERE c.run_id=?1 AND c.proposal_id=?2 ORDER BY c.rowid DESC LIMIT 1",
        params![run,proposal],
        |r| {
            let receipt: Option<String> = r.get(7)?;
            Ok(Execution {
                evidence: Evidence {id:r.get(0)?,approval:r.get(1)?,journal:r.get(2)?,checkpoint:r.get(3)?,
                    duration_ms:r.get(4)?,finished_at:r.get(5)?,exit_code:r.get(6)?,
                    receipt:receipt.and_then(|x|serde_json::from_str(&x).ok()),artifacts:Vec::new()},
                state:r.get(8)?,verified:r.get(9)?,current_approval:r.get(10)?,fingerprint:r.get(11)?,
                diagnostics:diagnostics(&r.get::<_,String>(12)?,&r.get::<_,String>(13)?,r.get(14)?),
            })
        },
    ).optional().map_err(sql)?;
    if let Some(mut found) = found {
        let mut statement = db.prepare("SELECT path FROM runtime_artifacts WHERE command_id=?1 AND status='published' ORDER BY path LIMIT 8").map_err(sql)?;
        found.evidence.artifacts = statement
            .query_map([&found.evidence.id], |r| r.get(0))
            .map_err(sql)?
            .collect::<rusqlite::Result<_>>()
            .map_err(sql)?;
        return Ok(Some(found));
    }
    Ok(None)
}

fn assess_command(
    db: &Connection,
    run: i64,
    root: &Dir,
    proposal: &Proposal,
    targets: &[&str],
) -> Result<Check> {
    let args = &proposal.command.args;
    let label = match (
        proposal.command.executable.as_str(),
        args.first().map(String::as_str),
    ) {
        ("tsc", Some("--noEmit")) => "Strict TypeScript · syntax, imports and signatures",
        ("node", Some("--check")) => "JavaScript syntax",
        ("python3", Some("-I")) => "Python syntax",
        _ => "Runtime tests · loaded imports",
    };
    let mut result = check(label, true, "awaiting_approval");
    result.command = Some(proposal.command.clone());
    let Some(done) = execution(db, run, proposal.id)? else {
        return Ok(result);
    };
    result.status = match done.state.as_str() {
        "approved" if done.current_approval => "awaiting_approval",
        "preparing" | "starting" | "running" | "stopping" => "running",
        "completed" | "failed" if done.evidence.receipt.is_some() => {
            let receipt = done.evidence.receipt.as_ref().expect("receipt checked");
            let paths = receipt
                .manifest
                .files
                .iter()
                .map(|file| file.path.clone())
                .collect();
            let live = input::capture(root, &proposal.command, &proposal.digest, paths);
            if receipt.manifest.fingerprint != done.fingerprint
                || !live.is_ok_and(|now| now.manifest == receipt.manifest)
                || targets.iter().any(|target| {
                    !receipt
                        .manifest
                        .files
                        .iter()
                        .any(|file| file.path == *target)
                })
            {
                result.diagnostics.push("Evidence does not match current reviewed inputs or is missing a mandatory input.".into());
                "stale"
            } else if done.verified {
                "passed"
            } else {
                "failed"
            }
        }
        "completed" | "failed" => "unavailable",
        _ => "pending",
    };
    if result.status != "passed" {
        result.diagnostics.extend(done.diagnostics);
    }
    result.evidence = Some(done.evidence);
    Ok(result)
}

struct Proposal {
    id: i64,
    command: Command,
    digest: String,
}

pub(crate) fn report(db: &Connection, run: i64) -> Result<Report> {
    evaluate(db, run, true)
}

fn evaluate(db: &Connection, run: i64, include_review: bool) -> Result<Report> {
    let (_, workspace, identity, _, _) = agent::run_scope(db, run)?;
    let access = match fs::access(db, workspace) {
        Ok(access) if access.identity == identity => access,
        _ => {
            return Ok(Report {
                review_ready: false,
                status: "verification_unavailable",
                checks: vec![check("Current workspace access", true, "unavailable")],
            })
        }
    };
    let mut query = db.prepare("SELECT path,state,observed_hash FROM agent_proposals WHERE run_id=?1 AND kind='file' ORDER BY id").map_err(sql)?;
    let files = query
        .query_map([run], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
            ))
        })
        .map_err(sql)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(sql)?;
    let mut query = db.prepare("SELECT id,after_text,digest FROM agent_proposals WHERE run_id=?1 AND kind='command' ORDER BY id").map_err(sql)?;
    let proposals = query
        .query_map([run], |r| {
            Ok((r.get(0)?, r.get::<_, String>(1)?, r.get(2)?))
        })
        .map_err(sql)?
        .map(|row| {
            let (id, json, digest) = row.map_err(sql)?;
            let command =
                serde_json::from_str(&json).map_err(|_| "Invalid stored verification command.")?;
            Ok(Proposal {
                id,
                command,
                digest,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let required = match agent::verification_requirements(db, run) {
        Ok(required) => required,
        Err(_) => {
            return Ok(Report {
                review_ready: false,
                status: "correction_required",
                checks: vec![check("Exact user requirements", true, "failed")],
            })
        }
    };
    let mut checks = Vec::new();
    let mut seen = Vec::new();
    for kind in [
        Language::TypeScript,
        Language::JavaScript,
        Language::Python,
        Language::Rust,
    ] {
        let mut targets: Vec<_> = files
            .iter()
            .filter(|file| language(&file.0) == Some(kind))
            .map(|file| file.0.as_str())
            .collect();
        if kind == Language::TypeScript {
            for entry in &proposals {
                if entry.command.executable == "node"
                    && entry
                        .command
                        .args
                        .first()
                        .is_some_and(|arg| arg == "--test")
                {
                    if let Some(path) = entry
                        .command
                        .args
                        .last()
                        .filter(|path| language(path) == Some(kind))
                    {
                        if !targets.contains(&path.as_str()) {
                            targets.push(path);
                        }
                    }
                }
            }
        }
        if targets.is_empty() {
            continue;
        }
        if kind == Language::Rust {
            for title in ["Cargo check", "Cargo test", "Cargo fmt / Clippy"] {
                checks.push(check(title, title != "Cargo fmt / Clippy", "unavailable"));
            }
            continue;
        }
        let static_tool = match kind {
            Language::TypeScript => "tsc",
            Language::JavaScript => "node",
            _ => "python3",
        };
        let static_arg = match kind {
            Language::TypeScript => "--noEmit",
            Language::JavaScript => "--check",
            _ => "-I",
        };
        for path in &targets {
            if let Some(p) = proposals.iter().find(|p| {
                p.command.executable == static_tool
                    && p.command.args.first().is_some_and(|x| x == static_arg)
                    && p.command.args.last().is_some_and(|x| x == path)
            }) {
                seen.push(p.id);
                checks.push(assess_command(db, run, &access.dir, p, &[*path])?);
            } else {
                let unavailable = path.ends_with(".tsx") || path.ends_with(".jsx");
                checks.push(check(
                    format!("{static_tool} {static_arg} · {path}"),
                    true,
                    if unavailable {
                        "unavailable"
                    } else {
                        "pending"
                    },
                ));
            }
        }
        let runtime = |p: &&Proposal| match kind {
            Language::Python => {
                p.command.executable == "python3"
                    && p.command.args.first().is_some_and(|x| x == "-m")
            }
            _ => {
                p.command.executable == "node"
                    && p.command.args.first().is_some_and(|x| x == "--test")
                    && p.command.args.last().and_then(|p| language(p)) == Some(kind)
            }
        };
        let tests: Vec<_> = targets
            .iter()
            .copied()
            .filter(|path| test_file(path))
            .collect();
        let entries: Vec<_> = proposals.iter().filter(runtime).collect();
        let missing = entries.is_empty()
            || ((kind != Language::Python)
                && tests.iter().any(|target| {
                    !entries
                        .iter()
                        .any(|p| p.command.args.last().is_some_and(|p| p == target))
                }));
        if missing {
            checks.push(check("Runtime tests for changed code", true, "pending"));
        }
        for p in entries {
            seen.push(p.id);
            checks.push(assess_command(db, run, &access.dir, p, &targets)?);
        }
        checks.push(check(
            "Project build, lint or optional analysis",
            false,
            "unavailable",
        ));
    }
    for command in &required.commands {
        if let Some(p) = proposals.iter().find(|p| &p.command == command) {
            if !seen.contains(&p.id) {
                checks.push(assess_command(db, run, &access.dir, p, &[])?);
            }
        } else {
            let mut missing = check("Exact requested command", true, "pending");
            missing.command = Some(command.clone());
            checks.push(missing);
        }
    }
    if !files.is_empty() && (!checks.is_empty() || !required.files.is_empty()) {
        let mut scope = check("Reviewed files and exact requested targets", true, "passed");
        if required
            .files
            .iter()
            .any(|target| !files.iter().any(|file| &file.0 == target))
        {
            scope.status = "failed";
        } else if files.iter().any(|(_, state, _)| state != "applied") {
            scope.status = "awaiting_approval";
        } else if let (Some(expected), Some(target)) =
            (&required.exact_content, required.files.first())
        {
            let expected = digest(expected);
            if !files
                .iter()
                .any(|(path, _, hash)| path == target && hash.as_ref() == Some(&expected))
            {
                scope.status = "failed";
            }
        }
        if scope.status == "passed"
            && files.iter().any(|(path, _, hash)| {
                fs::text(&access.dir, path).ok().flatten().map(digest) != *hash || hash.is_none()
            })
        {
            scope.status = "stale";
        }
        checks.push(scope);
    }
    for p in proposals
        .iter()
        .filter(|p| !seen.contains(&p.id) && !required.commands.contains(&p.command))
    {
        checks.push(assess_command(db, run, &access.dir, p, &[])?);
    }
    let (objective, review): (String, Option<String>) = db
        .query_row(
            "SELECT lower(objective),verification_review_json FROM agent_runs WHERE id=?1",
            [run],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(sql)?;
    if [
        "require project build",
        "propose cargo build",
        "propose npm run build",
    ]
    .iter()
    .any(|phrase| objective.contains(phrase))
    {
        checks.push(check("Requested project build", true, "unavailable"));
    }
    let review_ready =
        !checks.is_empty() && checks.iter().all(|c| !c.required || c.status == "passed");
    let required_review = objective.contains("require independent verification");
    if include_review && (!checks.is_empty() || required_review) {
        let mut result = check(
            "Independent review of behavior and qualitative requirements",
            required_review,
            if review_ready {
                "awaiting_approval"
            } else {
                "pending"
            },
        );
        let signature = review_signature(&checks)?;
        if let Some(review) = review.and_then(|s| serde_json::from_str::<Review>(&s).ok()) {
            result.required |= review.survived_mutation;
            if review_ready && review.signature == signature {
                if review.survived_mutation {
                    result.status = "failed";
                    result.title = "Independent mutation review".into();
                    result.diagnostics.push(format!(
                        "Reviewer observed a surviving mutation: {}",
                        review.note
                    ));
                } else {
                    result.status = "passed";
                    result.diagnostics.push(review.note.clone());
                }
                result.review = Some(review);
            } else {
                result.status = "stale";
            }
        }
        checks.push(result);
    }
    Ok(Report {
        status: summarize(&checks),
        review_ready,
        checks,
    })
}

pub(crate) fn guard_change(path: &str, before: &str, after: &str) -> Result<()> {
    let forbidden = [
        "@ts-ignore",
        "@ts-nocheck",
        "@ts-expect-error",
        ":any",
        "as any",
        "<any>",
        "new Function(",
        "eval(",
    ];
    if language(path) == Some(Language::TypeScript) {
        let normalized = |text: &str| {
            text.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .replace(": ", ":")
                .replace("as  any", "as any")
        };
        let old = normalized(before);
        let new = normalized(after);
        if forbidden
            .iter()
            .any(|pattern| new.matches(pattern).count() > old.matches(pattern).count())
        {
            return Err("The proposed TypeScript change adds a suppression, explicit any, or dynamic evaluation. Review and correct it without bypassing verification.".into());
        }
    }
    if path
        .rsplit('/')
        .next()
        .is_some_and(|name| name.starts_with("tsconfig") && name.ends_with(".json"))
    {
        let disables = |text: &str| {
            let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
            [
                "\"strict\":false",
                "\"strictNullChecks\":false",
                "\"noImplicitAny\":false",
                "\"noCheck\":true",
            ]
            .iter()
            .any(|pattern| text.contains(pattern))
        };
        if disables(after) && !disables(before) {
            return Err("The proposed configuration disables mandatory TypeScript checks.".into());
        }
    }
    if test_file(path) && language(path).is_some() {
        for marker in [
            ".skip(",
            ".todo(",
            ".only(",
            "test(",
            "it(",
            "assert.",
            "def test_",
        ] {
            let previous = before.matches(marker).count();
            let current = after.matches(marker).count();
            let disables = matches!(marker, ".skip(" | ".todo(" | ".only(");
            if (disables && current > previous) || (!disables && current < previous) {
                return Err("The proposed change removes test assertions or changes test discovery. Review the correction without weakening the existing tests.".into());
            }
        }
    }
    Ok(())
}

#[derive(Serialize, Deserialize)]
struct Review {
    #[serde(default)]
    survived_mutation: bool,
    note: String,
    journal: String,
    checkpoint: i64,
    signature: String,
}

fn review_signature(checks: &[Check]) -> Result<String> {
    serde_json::to_vec(checks)
        .map(digest)
        .map_err(|_| "Cannot encode reviewed verification evidence.".into())
}

pub(crate) fn record_review(
    db: &Database,
    run: i64,
    note: &str,
    survived_mutation: bool,
) -> Result<()> {
    let note = note.trim();
    if !(12..=320).contains(&note.len())
        || fs::sensitive(note)
        || note.chars().any(char::is_control)
    {
        return Err(
            "Record a short independent verification observation without sensitive data.".into(),
        );
    }
    let mut connection = db.lock()?;
    let tx = connection.transaction().map_err(sql)?;
    let (session, workspace, _, state, _) = agent::run_scope(&tx, run)?;
    if !matches!(state.as_str(), "paused" | "completed" | "awaiting_approval") {
        return Err("Review the active plan before recording independent verification.".into());
    }
    let evaluated = evaluate(&tx, run, false)?;
    if !evaluated.review_ready {
        return Err(
            "The machine checks must pass on current files before recording independent review."
                .into(),
        );
    }
    if report(&tx, run)?.checks.iter().any(|c| c.review.is_some()) {
        return Err("These exact checks have already been independently reviewed.".into());
    }
    let checkpoint = crate::continuity::checkpoint(
        &tx,
        Some(session),
        None,
        "Independent verification review",
        "verification_review",
    )?;
    let journal = crate::journal::pending(
        &tx,
        Some(workspace),
        Some(session),
        "agent.verification_review",
        "user_confirmed",
    )?;
    crate::journal::start(&tx, &journal)?;
    crate::journal::finish(&tx, &journal, "completed", true, Some(checkpoint))?;
    let receipt = Review {
        survived_mutation,
        note: note.into(),
        journal,
        checkpoint,
        signature: review_signature(&evaluated.checks)?,
    };
    let encoded = serde_json::to_string(&receipt)
        .map_err(|_| "Cannot encode independent verification review.")?;
    tx.execute(
        "UPDATE agent_runs SET verification_review_json=?2 WHERE id=?1",
        params![run, encoded],
    )
    .map_err(sql)?;
    agent::rollup(&tx, run)?;
    tx.commit().map_err(sql)
}

pub(crate) fn snapshot_refs(db: &Connection, run: i64) -> Result<serde_json::Value> {
    fn references(report: Report) -> serde_json::Value {
        serde_json::json!({
            "status":report.status,
            "checks":report.checks.iter().take(24).map(|c|serde_json::json!({
                "title":c.title,"required":c.required,"status":c.status,
                "execution":c.evidence.as_ref().map(|e| &e.id),
                "journal":c.evidence.as_ref().and_then(|e| e.journal.as_ref()),
                "checkout":c.evidence.as_ref().and_then(|e|e.receipt.as_ref()).map(|r| &r.manifest.fingerprint),
                "review":c.review.as_ref().map(|review| &review.journal)
            })).collect::<Vec<_>>(),
            "diagnostics":report.correction_context()
        })
    }
    let mut snapshot = references(report(db, run)?);
    let previous: Option<i64> = db
        .query_row(
            "SELECT previous_run_id FROM agent_runs WHERE id=?1",
            [run],
            |r| r.get(0),
        )
        .map_err(sql)?;
    if let Some(base) = correction_base(db, previous)? {
        snapshot["previous_failure"] =
            serde_json::json!({"run":base,"verification":references(report(db,base)?)});
    }
    Ok(snapshot)
}

/// A failed planning retry has no file proposals. Continue to use the last
/// verification failure in the same objective so the next retry stays scoped.
pub(crate) fn correction_base(db: &Connection, previous: Option<i64>) -> Result<Option<i64>> {
    let Some(previous) = previous else {
        return Ok(None);
    };
    let mut query = db.prepare("WITH RECURSIVE prior(id) AS (
        SELECT ?1 UNION SELECT r.previous_run_id FROM agent_runs r JOIN prior p ON r.id=p.id WHERE r.previous_run_id IS NOT NULL
    ) SELECT p.id FROM prior p WHERE EXISTS(SELECT 1 FROM agent_proposals f WHERE f.run_id=p.id AND f.kind='file' AND f.state='applied')
      ORDER BY p.id DESC LIMIT 1").map_err(sql)?;
    let candidate: Option<i64> = query
        .query_row([previous], |r| r.get(0))
        .optional()
        .map_err(sql)?;
    match candidate {
        Some(id) if report(db, id)?.status == "correction_required" => Ok(Some(id)),
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_passing_runtime_cannot_override_a_mandatory_static_failure() {
        let passed = check("Runtime", true, "passed");
        let unavailable = check("Rust", true, "unavailable");
        assert_eq!(
            summarize(&[passed, unavailable]),
            "verification_unavailable"
        );
        assert_eq!(
            summarize(&[
                check("Runtime", true, "passed"),
                check("Compiler", true, "failed")
            ]),
            "correction_required"
        );
        assert_eq!(
            summarize(&[
                check("Runtime", true, "passed"),
                check("Compiler", true, "stale")
            ]),
            "partially_verified"
        );
        assert_eq!(
            summarize(&[
                check("Runtime", true, "passed"),
                check("Compiler", true, "passed")
            ]),
            "fully_verified"
        );
    }

    #[test]
    fn safeguards_block_added_suppressions_and_removing_existing_tests() {
        assert!(guard_change(
            "tests/check.mts",
            "",
            "// @ts-ignore\ntest('real', () => {});"
        )
        .is_err());
        assert!(guard_change("tests/check.mts", "", "let unsafeValue: any;").is_err());
        assert!(guard_change("tests/check.mts", "test('real', () => {});", "").is_err());
        assert!(
            guard_change("tsconfig.json", r#"{"strict":true}"#, r#"{"strict":false}"#).is_err()
        );
        assert!(guard_change(
            "tests/check.mts",
            "test('real', () => {});",
            "test('better', () => {});"
        )
        .is_ok());
    }
}

use crate::{
    agent_workspace as fs,
    context_budget::Budget,
    db::{sql, Result},
    integrity::digest,
};
use cap_std::fs::Dir;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SourceRef {
    pub path: String,
    pub start_line: usize,
    pub end_line: usize,
    pub sha256: String,
}

#[derive(Serialize)]
pub struct Excerpt {
    #[serde(flatten)]
    pub source: SourceRef,
    pub text: String,
    pub total_lines: usize,
}

pub fn excerpt(path: &str, source: &str, start: usize, count: usize) -> Result<Excerpt> {
    let lines = source.lines().collect::<Vec<_>>();
    if start == 0 || start > lines.len().max(1) || !(1..=64).contains(&count) {
        return Err("Choose an existing start line and a range of 1–64 lines.".into());
    }
    let mut bytes = 0;
    let text = lines
        .iter()
        .skip(start - 1)
        .take(count)
        .take_while(|line| {
            bytes += line.len() + 1;
            bytes <= 3200
        })
        .copied()
        .collect::<Vec<_>>();
    if text.is_empty() && !lines.is_empty() {
        return Err(
            "This source line exceeds the excerpt limit. Choose another start line.".into(),
        );
    }
    Ok(Excerpt {
        source: SourceRef {
            path: path.into(),
            start_line: start,
            end_line: start + text.len().saturating_sub(1),
            sha256: digest(source),
        },
        text: text.join("\n"),
        total_lines: lines.len(),
    })
}

fn is_source(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, ext)| {
        matches!(
            ext,
            "ts" | "tsx" | "mts" | "cts" | "js" | "mjs" | "cjs" | "rs" | "py" | "md" | "toml"
        )
    })
}

fn paths(objective: &str) -> impl Iterator<Item = &str> {
    objective
        .split_inclusive(|ch: char| {
            ch.is_whitespace()
                || ['`', '"', '\'', '“', '”', ',', ';', '(', ')', '[', ']'].contains(&ch)
        })
        .scan(("", 0usize), |previous, word| {
            let word = word
                .trim_matches(|ch: char| {
                    ch.is_whitespace()
                        || ['`', '"', '\'', '“', '”', ',', ';', '(', ')', '[', ']'].contains(&ch)
                })
                .trim_end_matches(['.', ':', '?', '!']);
            let import_specifier = (word.starts_with("./") || word.starts_with("../"))
                && (previous.0.eq_ignore_ascii_case("import")
                    || previous.0.eq_ignore_ascii_case("from") && previous.1 > 0);
            if !word.is_empty() {
                let import = if word.eq_ignore_ascii_case("import") {
                    8
                } else if [
                    "create", "edit", "write", "read", "inspect", "propose", "run",
                ]
                .iter()
                .any(|verb| word.eq_ignore_ascii_case(verb))
                    || word.ends_with(['.', ';'])
                {
                    0
                } else {
                    previous.1.saturating_sub(1)
                };
                *previous = (word, import);
            }
            Some((word, import_specifier))
        })
        .filter_map(|(word, import)| (!import && is_source(word)).then_some(word))
}

pub fn validate_targets(objective: &str) -> Result<()> {
    for path in paths(objective).filter(|path| !path.contains("://")) {
        fs::validate_path(path)?;
    }
    Ok(())
}

fn words(objective: &str) -> BTreeSet<String> {
    objective
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|word| word.len() >= 5 && !fs::sensitive(word))
        .map(str::to_ascii_lowercase)
        .collect()
}

pub fn retrieve(
    root: &Dir,
    objective: &str,
    entries: &[fs::Entry],
    previous: &[SourceRef],
) -> Result<(Vec<Excerpt>, usize)> {
    let mut excerpts = Vec::new();
    let mut used = BTreeSet::new();
    let mut stale = 0;
    for reference in previous {
        let current = fs::text(root, &reference.path).ok().flatten();
        if let Some(text) = current.filter(|text| digest(text) == reference.sha256) {
            if !used.contains(&reference.path) {
                excerpts.push(excerpt(
                    &reference.path,
                    &text,
                    reference.start_line,
                    reference.end_line - reference.start_line + 1,
                )?);
                used.insert(reference.path.clone());
            }
        } else {
            stale += 1;
        }
    }

    let hints = words(objective);
    let score = |path: &str| {
        let path = path.to_ascii_lowercase();
        hints
            .iter()
            .filter(|word| path.contains(word.as_str()))
            .count()
    };
    let mut ranked = entries
        .iter()
        .filter(|entry| {
            !entry.directory && is_source(&entry.path) && entry.bytes <= fs::MAX_FILE as u64
        })
        .collect::<Vec<_>>();
    ranked.sort_by_key(|entry| (std::cmp::Reverse(score(&entry.path)), entry.path.as_str()));
    let explicit = paths(objective)
        .filter(|path| !path.contains("://"))
        .collect::<Vec<_>>();
    let exact = explicit.iter().copied().chain(
        ranked
            .iter()
            .filter(|item| score(&item.path) > 0)
            .take(12)
            .map(|entry| entry.path.as_str()),
    );
    for path in exact {
        if excerpts.len() >= 5 || !used.insert(path.into()) {
            continue;
        }
        let Ok(Some(text)) = fs::text(root, path) else {
            continue;
        };
        let start = text
            .lines()
            .position(|line| {
                let lower = line.to_ascii_lowercase();
                hints.iter().any(|word| lower.contains(word.as_str()))
            })
            .map_or(1, |line| line.saturating_sub(5).max(1));
        if let Ok(part) = excerpt(path, &text, start, 38) {
            excerpts.push(part);
        }
    }
    Ok((excerpts, stale))
}

#[derive(Clone, Default, Deserialize, Serialize)]
pub struct Details {
    #[serde(default)]
    pub(super) dependencies: Vec<super::preflight::Dependency>,
    pub termination: Option<String>,
    pub reasoning_reported: Option<u64>,
    pub configured_window: usize,
    pub output_limit: Option<usize>,
    pub native_reads: bool,
    pub budget: Option<Budget>,
    pub inspection_budget: Option<Budget>,
    pub sources: Vec<SourceRef>,
    pub memory_refs: Vec<(i64, String)>,
    pub tool_results: Vec<ToolResult>,
    pub stale_sources: usize,
    pub reused_sources: usize,
    pub input_reported: Option<u64>,
    pub output_reported: Option<u64>,
    pub context_ms: Option<u64>,
    pub retrieval_ms: Option<u64>,
    pub provider_requests: usize,
    #[serde(default)]
    pub compaction_id: Option<i64>,
    #[serde(default)]
    pub history_before: usize,
    #[serde(default)]
    pub history_used: usize,
    #[serde(default)]
    pub compaction_deferred: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) requirements: Option<super::requirements::Requirements>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) outline: Option<super::Plan>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct ToolResult {
    pub tool: String,
    pub bytes: usize,
    pub included: bool,
}

#[derive(Serialize)]
pub struct Attempt {
    pub number: u8,
    pub request_id: String,
    pub stage: String,
    pub duration_ms: Option<u64>,
    pub error: Option<String>,
    pub details: Details,
}

pub fn start(db: &Connection, run: i64, number: u8, details: &Details) -> Result<()> {
    db.execute("INSERT INTO planning_attempts(run_id,attempt,request_id,stage,details,started_at) VALUES(?1,?2,?3,'workspace_inspection',?4,strftime('%Y-%m-%d %H:%M:%f', 'now'))",
        params![run,number,uuid::Uuid::new_v4().to_string(),encode(details)?]).map_err(sql)?;
    Ok(())
}

fn encode(details: &Details) -> Result<String> {
    serde_json::to_string(details).map_err(|_| "Cannot encode planning diagnostics.".into())
}

pub fn update(db: &Connection, run: i64, number: u8, stage: &str, details: &Details) -> Result<()> {
    db.execute("UPDATE planning_attempts SET stage=?3,details=json_set(?4,'$.retry',json_extract(details,'$.retry'),'$.limits',json_extract(details,'$.limits')) WHERE run_id=?1 AND attempt=?2 AND duration_ms IS NULL",
        params![run,number,stage,encode(details)?]).map_err(sql)?;
    Ok(())
}

pub fn finish(db: &Connection, run: i64, stage: &str, error: Option<&str>) -> Result<()> {
    db.execute("UPDATE planning_attempts SET stage=?2,error=?3,duration_ms=CAST(max(0,(julianday('now')-julianday(started_at))*86400000) AS INTEGER)
        WHERE run_id=?1 AND duration_ms IS NULL", params![run,stage,error]).map_err(sql)?;
    Ok(())
}

pub fn attempts(db: &Connection, run: i64) -> Result<Vec<Attempt>> {
    let mut query = db.prepare("SELECT attempt,request_id,stage,duration_ms,error,details FROM planning_attempts WHERE run_id=?1 ORDER BY attempt").map_err(sql)?;
    let rows = query
        .query_map([run], |r| {
            let raw: String = r.get(5)?;
            let details = serde_json::from_str(&raw).map_err(|e| {
                rusqlite::Error::FromSqlConversionFailure(
                    5,
                    rusqlite::types::Type::Text,
                    Box::new(e),
                )
            })?;
            Ok(Attempt {
                number: r.get(0)?,
                request_id: r.get(1)?,
                stage: r.get(2)?,
                duration_ms: r.get(3)?,
                error: r.get(4)?,
                details,
            })
        })
        .map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_module_specifier_does_not_become_a_workspace_target() {
        let objective = "Inspect src/integrityView.ts and import the actual tokenLabel from '../src/integrityView.ts'. Propose exactly one create_file for tests/token-label.test.mts.";
        validate_targets(objective).unwrap();
        assert_eq!(
            paths(objective).collect::<Vec<_>>(),
            ["src/integrityView.ts", "tests/token-label.test.mts"]
        );
        for invalid in [
            "Inspect ../src/integrityView.ts",
            "import '../src/integrityView.ts' then write ../private.ts",
            "Edit /somewhere/auth.ts",
            "Read src/credentials.ts",
        ] {
            assert!(validate_targets(invalid).is_err(), "{invalid}");
        }
    }
}

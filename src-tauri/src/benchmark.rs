use crate::db::{sql, Result};
use rusqlite::{params, Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::{path::Path, time::Duration};

#[cfg(test)]
pub(crate) mod suite;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum FailureCategory {
    AnchorMismatch,
    AmbiguousAnchor,
    StaleSourceHash,
    InvalidStructuredOutput,
    InvalidPath,
    MissingDeclaration,
    IncorrectSemanticFix,
    CompilerFailure,
    RuntimeFailure,
    IncompleteRequirementCoverage,
    SurvivingMutation,
    ContextExhaustion,
    OutputTruncation,
    ProviderFailure,
    ResourceAdmissionRejection,
    Timeout,
    PermissionDenial,
    VerificationUnavailable,
}

pub(crate) use FailureCategory as Failure;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct Issue {
    pub category: Failure,
    pub origin: String,
    pub detail: String,
    pub secondary: Option<Failure>,
}

#[derive(Clone, Default, Debug, Deserialize, Serialize)]
pub(crate) struct Attempt {
    pub anchor_dependent: bool,
    pub model_requests: u8,
    pub proposed_edits: u8,
    pub accepted_edits: u8,
    pub estimated_input: Option<usize>,
    pub provider_input: Option<u64>,
    pub provider_output: Option<u64>,
    pub provider_reasoning: Option<u64>,
    pub termination: Option<String>,
    pub generation_ms: Option<u64>,
    pub verification_ms: Option<u64>,
    pub resource: Option<crate::intelligence::resources::Sample>,
    pub issue: Option<Issue>,
    pub evidence: Vec<serde_json::Value>,
    pub result_hash: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct Cell {
    pub task: String,
    pub category: String,
    pub variant: String,
    pub state: String,
    pub fixture_hash: String,
    pub attempts: Vec<Attempt>,
    pub wall_ms: u64,
}

#[derive(Deserialize, Serialize)]
pub(crate) struct Report {
    pub id: String,
    pub suite: String,
    pub configuration: serde_json::Value,
    pub paused: bool,
    pub cells: Vec<Cell>,
    pub metrics: Vec<Metrics>,
}

#[derive(Default, Debug, Deserialize, Serialize)]
pub(crate) struct Metrics {
    pub variant: String,
    pub evaluated_tasks: u32,
    pub first_success: u32,
    pub final_success: u32,
    pub anchor_failures: u32,
    pub anchor_attempts: u32,
    pub tasks_with_anchor_failures: u32,
    pub semantic_failures: u32,
    pub evaluated_fixes: u32,
    pub model_requests: u32,
    pub reported_input: Option<u64>,
    pub reported_output: Option<u64>,
    pub estimated_input: Option<u64>,
    pub input_samples: u32,
    pub output_samples: u32,
    pub wall_ms: u64,
}

impl Metrics {
    fn from_cells(variant: &str, cells: &[Cell]) -> Self {
        let mut metrics = Self {
            variant: variant.into(),
            ..Self::default()
        };
        for cell in cells
            .iter()
            .filter(|c| c.variant == variant && matches!(c.state.as_str(), "verified" | "failed"))
        {
            metrics.evaluated_tasks += 1;
            let success = cell.state == "verified";
            metrics.final_success += u32::from(success);
            metrics.first_success += u32::from(success && cell.attempts.len() == 1);
            metrics.wall_ms += cell.wall_ms;
            let mut anchor_in_task = false;
            for a in &cell.attempts {
                let category = a.issue.as_ref().map(|i| i.category);
                let anchor_failure = matches!(
                    category,
                    Some(Failure::AnchorMismatch | Failure::AmbiguousAnchor)
                );
                anchor_in_task |= anchor_failure;
                metrics.anchor_attempts += u32::from(a.anchor_dependent);
                metrics.anchor_failures += u32::from(anchor_failure && a.anchor_dependent);
                metrics.evaluated_fixes += u32::from(a.evidence.iter().any(|e| {
                    e["phase"] == "runtime" && e["exit_code"].is_i64() && e["cleanup"] == "verified"
                }));
                metrics.semantic_failures +=
                    u32::from(category == Some(Failure::IncorrectSemanticFix));
                metrics.model_requests += u32::from(a.model_requests);
                for (slot, measurement) in [
                    (&mut metrics.reported_input, a.provider_input),
                    (&mut metrics.reported_output, a.provider_output),
                    (
                        &mut metrics.estimated_input,
                        a.estimated_input.map(|n| n as u64),
                    ),
                ] {
                    if let Some(n) = measurement {
                        *slot = Some(slot.unwrap_or_default() + n);
                    }
                }
                metrics.input_samples += u32::from(a.provider_input.is_some());
                metrics.output_samples += u32::from(a.provider_output.is_some());
            }
            metrics.tasks_with_anchor_failures += u32::from(anchor_in_task);
        }
        metrics
    }
}

#[cfg(test)]
use rusqlite::OptionalExtension;

pub const SUITE: &str = "genesis-v1";
#[cfg(test)]
pub const INDEX: &str = include_str!("../../benchmarks/genesis-v1/index.json");
pub const NEXT_INDEX: &str = include_str!("../../benchmarks/genesis-v1.1/index.json");
pub const QUALIFICATION: &str = include_str!("../../benchmarks/genesis-v1.1/qualification.json");
const DATABASE: &str = "genesis.sqlite3";

fn connection(root: &Path, write: bool) -> Result<Option<Connection>> {
    let path = root.join(DATABASE);
    if !path.exists() && !write {
        return Ok(None);
    }
    let root = root
        .canonicalize()
        .map_err(|_| "Benchmark directory is unavailable.")?;
    let path = root.join(DATABASE);
    let flags = if write {
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    let db =
        Connection::open_with_flags(path, flags | OpenFlags::SQLITE_OPEN_NOFOLLOW).map_err(sql)?;
    db.busy_timeout(Duration::from_secs(3)).map_err(sql)?;
    Ok(Some(db))
}

pub fn report(root: &Path) -> Result<Vec<Report>> {
    let Some(db) = connection(root, false)? else {
        return Ok(Vec::new());
    };
    let mut runs = db
        .prepare("SELECT id,config,paused FROM runs ORDER BY rowid DESC LIMIT 20")
        .map_err(sql)?;
    let rows = runs
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, bool>(2)?,
            ))
        })
        .map_err(sql)?;
    let mut result = Vec::new();
    for row in rows {
        let (id, config, paused) = row.map_err(sql)?;
        let mut stmt = db
            .prepare("SELECT document FROM cells WHERE run=?1 ORDER BY task,variant LIMIT 90")
            .map_err(sql)?;
        let cells = stmt
            .query_map([&id], |r| r.get::<_, String>(0))
            .map_err(sql)?
            .map(|row| decode(&row.map_err(sql)?))
            .collect::<Result<Vec<Cell>>>()?;
        let metrics = ["anchored", "hash_bound", "standard"]
            .into_iter()
            .filter(|v| cells.iter().any(|c| c.variant == *v))
            .map(|v| Metrics::from_cells(v, &cells))
            .collect();
        let configuration: serde_json::Value = decode(&config)?;
        let version = configuration["suite"].as_str().unwrap_or(SUITE).to_owned();
        result.push(Report {
            id,
            suite: version,
            configuration,
            paused,
            cells,
            metrics,
        });
    }
    Ok(result)
}

fn decode<T: serde::de::DeserializeOwned>(value: &str) -> Result<T> {
    serde_json::from_str(value).map_err(|_| "Unreadable benchmark checkpoint.".into())
}

pub fn pause(root: &Path, run: &str, paused: bool) -> Result<()> {
    if run.len() > 80 || !root.join(DATABASE).is_file() {
        return Err("Benchmark run is unavailable.".into());
    }
    let db = connection(root, true)?.ok_or("Benchmark database is unavailable.")?;
    if db
        .execute(
            "UPDATE runs SET paused=?1 WHERE id=?2",
            params![paused, run],
        )
        .map_err(sql)?
        != 1
    {
        return Err("Benchmark run is unavailable.".into());
    }
    Ok(())
}

#[cfg(test)]
pub(crate) struct Store(Connection);

#[cfg(test)]
impl Store {
    pub fn open(root: &Path, run: &str, configuration: &serde_json::Value) -> Result<Self> {
        std::fs::create_dir_all(root).map_err(|_| "Cannot create benchmark data folder.")?;
        let mut db = connection(root, true)?.ok_or("Benchmark database is unavailable.")?;
        db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA foreign_keys=ON;
            CREATE TABLE IF NOT EXISTS runs(id TEXT PRIMARY KEY,config TEXT NOT NULL,paused INTEGER NOT NULL DEFAULT 0);
            CREATE TABLE IF NOT EXISTS cells(run TEXT REFERENCES runs(id),task TEXT,variant TEXT,document TEXT NOT NULL,
                candidate TEXT, PRIMARY KEY(run,task,variant));").map_err(sql)?;
        let tx = db.transaction().map_err(sql)?;
        let encoded = configuration.to_string();
        tx.execute(
            "INSERT OR IGNORE INTO runs(id,config) VALUES(?1,?2)",
            params![run, encoded],
        )
        .map_err(sql)?;
        let existing: String = tx
            .query_row("SELECT config FROM runs WHERE id=?1", [run], |r| r.get(0))
            .map_err(sql)?;
        if existing != encoded {
            return Err("Benchmark configuration differs from the frozen checkpoint.".into());
        }
        tx.commit().map_err(sql)?;
        Ok(Self(db))
    }

    pub fn load(&self, run: &str, cell: &Cell) -> Result<Option<(Cell, Option<String>)>> {
        self.0
            .query_row(
                "SELECT document,candidate FROM cells WHERE run=?1 AND task=?2 AND variant=?3",
                params![run, cell.task, cell.variant],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?)),
            )
            .optional()
            .map_err(sql)?
            .map(|(document, candidate)| {
                let mut saved: Cell = decode(&document)?;
                if saved.category == "held_out" {
                    // Corrections can observe the stage verdict. The detailed evidence remains
                    // in the immutable receipts and is never included in a held-out prompt.
                    for attempt in &mut saved.attempts {
                        if let Some(issue) = &mut attempt.issue {
                            issue.detail = "The previous candidate did not satisfy a mandatory check. Reassess the original objective and visible source.".into();
                        }
                    }
                }
                Ok((saved, candidate))
            })
            .transpose()
    }

    pub fn save(
        &self,
        run: &str,
        cell: &Cell,
        candidate: Option<&str>,
        expected: &str,
    ) -> Result<()> {
        let document =
            serde_json::to_string(cell).map_err(|_| "Cannot encode benchmark checkpoint.")?;
        let starts_dispatch =
            expected != cell.state && matches!(cell.state.as_str(), "generating" | "verifying");
        let n = if expected == "new" {
            self.0.execute("INSERT OR IGNORE INTO cells(run,task,variant,document,candidate)
                SELECT ?1,?2,?3,?4,?5 WHERE EXISTS(SELECT 1 FROM runs WHERE id=?1 AND paused=0)
                AND (?6=0 OR NOT EXISTS(SELECT 1 FROM cells WHERE run=?1 AND variant<>?3))",
                params![run,cell.task,cell.variant,document,candidate,cell.category=="held_out"])
        } else {
            self.0.execute("UPDATE cells SET document=?4,candidate=?5 WHERE run=?1 AND task=?2 AND variant=?3
                AND json_extract(document,'$.state')=?6 AND (?7=0 OR EXISTS(SELECT 1 FROM runs WHERE id=?1 AND paused=0))",
                params![run,cell.task,cell.variant,document,candidate,expected,starts_dispatch])
        }.map_err(sql)?;
        if n != 1 {
            return Err("Benchmark paused or checkpoint already changed.".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_retains_terminal_result_and_counts_only_evaluated_attempts() {
        let dir = tempfile::tempdir().unwrap();
        let config = serde_json::json!({"context":8192});
        let store = Store::open(dir.path(), "fixture", &config).unwrap();
        let mut cell = Cell {
            task: "C01".into(),
            category: "compiler".into(),
            variant: "anchored".into(),
            state: "generating".into(),
            fixture_hash: "fixture".into(),
            attempts: vec![],
            wall_ms: 0,
        };
        store.save("fixture", &cell, None, "new").unwrap();
        drop(store);
        let store = Store::open(dir.path(), "fixture", &config).unwrap();
        assert_eq!(
            store.load("fixture", &cell).unwrap().unwrap().0.state,
            "generating"
        );
        assert!(store.save("fixture", &cell, None, "new").is_err());
        cell.state = "failed".into();
        cell.attempts.push(Attempt {
            anchor_dependent: true,
            model_requests: 1,
            issue: Some(Issue {
                category: Failure::AnchorMismatch,
                origin: "edit_validation".into(),
                detail: "Missing".into(),
                secondary: None,
            }),
            ..Attempt::default()
        });
        store.save("fixture", &cell, None, "generating").unwrap();
        let reports = report(dir.path()).unwrap();
        let summary = &reports[0].metrics[0];
        assert_eq!(
            (
                summary.evaluated_tasks,
                summary.anchor_failures,
                summary.anchor_attempts,
                summary.semantic_failures
            ),
            (1, 1, 1, 0)
        );
        assert_eq!(summary.reported_input, None);
        assert!(Store::open(dir.path(), "fixture", &serde_json::json!({})).is_err());
        pause(dir.path(), "fixture", true).unwrap();
        cell.state = "generating".into();
        assert!(store.save("fixture", &cell, None, "failed").is_err());
        cell.task = "C02".into();
        assert!(store.save("fixture", &cell, None, "new").is_err());
        pause(dir.path(), "fixture", false).unwrap();
        store.save("fixture", &cell, None, "new").unwrap();
        pause(dir.path(), "fixture", true).unwrap();
        store.save("fixture", &cell, None, "generating").unwrap();
    }

    #[test]
    fn held_out_resume_exposes_only_a_generic_verdict_to_correction() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(
            dir.path(),
            "held-out",
            &serde_json::json!({"partition":"held_out"}),
        )
        .unwrap();
        let mut cell = Cell {
            task: "H03".into(),
            category: "held_out".into(),
            variant: "standard".into(),
            state: "generating".into(),
            fixture_hash: "fixture".into(),
            attempts: vec![],
            wall_ms: 0,
        };
        store.save("held-out", &cell, None, "new").unwrap();
        cell.state = "retry_ready".into();
        cell.attempts.push(Attempt {
            issue: Some(Issue { category:Failure::CompilerFailure, origin:"compiler".into(),
                detail:"evaluate.mts: hidden assertion signature".into(), secondary:None }),
            evidence:vec![serde_json::json!({"phase":"static","diagnostics":["evaluate.mts: hidden assertion signature"]})],
            ..Attempt::default()
        });
        store.save("held-out", &cell, None, "generating").unwrap();
        let (resumed, _) = store.load("held-out", &cell).unwrap().unwrap();
        cell.task = "H04".into();
        cell.variant = "hash_bound".into();
        assert!(store.save("held-out", &cell, None, "new").is_err());
        let attempt = &resumed.attempts[0];
        assert!(!attempt
            .issue
            .as_ref()
            .unwrap()
            .detail
            .contains("evaluate.mts"));
        assert_eq!(
            attempt.evidence[0]["diagnostics"][0],
            "evaluate.mts: hidden assertion signature"
        );
    }
}

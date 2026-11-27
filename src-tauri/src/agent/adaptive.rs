//! Admission derives exclusively from durable attempts in this objective's lineage.
use crate::db::{sql, Result};
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize)]
pub(crate) struct Limits {
    pub planning: u32,
    pub schema: u32,
    pub substantive: u32,
    pub requests: u32,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            planning: 2,
            schema: 2,
            substantive: 3,
            requests: 16,
        }
    }
}

impl Limits {
    fn validate(self) -> Result<Self> {
        if self.planning > 2
            || self.schema > 2
            || !(1..=3).contains(&self.substantive)
            || !(3..=16).contains(&self.requests)
        {
            return Err("Correction limits must fit the supported ranges (planning/schema 0–2, substantive 1–3, requests 3–16).".into());
        }
        Ok(self)
    }

    pub(super) fn configured() -> Result<Self> {
        match std::env::var("CONTINUUM_CORRECTION_LIMITS") {
            Ok(json) => serde_json::from_str::<Self>(&json)
                .map_err(|_| "Invalid CONTINUUM_CORRECTION_LIMITS JSON.")?
                .validate(),
            Err(std::env::VarError::NotPresent) => Ok(Self::default()),
            Err(_) => Err("Invalid correction configuration encoding.".into()),
        }
    }
}

#[derive(Default, Serialize)]
pub(crate) struct Usage {
    pub planning: u32,
    pub schema: u32,
    pub preflight: u32,
    pub diagnostic: u32,
    pub requests: u32,
    pub limits: Limits,
}

pub(crate) fn usage(db: &Connection, run: i64) -> Result<Usage> {
    let encoded: Option<String> = db.query_row("WITH RECURSIVE lineage(id) AS (SELECT ?1 UNION SELECT previous_run_id FROM agent_runs JOIN lineage USING(id) WHERE previous_run_id IS NOT NULL) SELECT json_extract(details,'$.limits') FROM planning_attempts WHERE run_id IN lineage ORDER BY run_id,attempt LIMIT 1",[run], |r| r.get(0)).optional().map_err(sql)?.flatten();
    let limits = match encoded {
        Some(json) => serde_json::from_str::<Limits>(&json)
            .map_err(|_| "Invalid saved correction limits.")?
            .validate()?,
        None => Limits::default(),
    };
    db.query_row("WITH RECURSIVE lineage(id) AS (SELECT ?1 UNION SELECT previous_run_id FROM agent_runs JOIN lineage USING(id) WHERE previous_run_id IS NOT NULL)
      SELECT total(json_extract(details,'$.retry')='planning'),total(json_extract(details,'$.retry')='schema'),
      total(json_extract(details,'$.retry')='preflight'),total(json_extract(details,'$.retry')='diagnostic'),
      total(json_extract(details,'$.provider_requests')) FROM planning_attempts WHERE run_id IN lineage",[run],|r|Ok(Usage{
        planning:r.get::<_,f64>(0)? as u32,schema:r.get::<_,f64>(1)? as u32,preflight:r.get::<_,f64>(2)? as u32,
        diagnostic:r.get::<_,f64>(3)? as u32,requests:r.get::<_,f64>(4)? as u32,limits
      })).map_err(sql)
}

impl Usage {
    pub fn admit(&self, kind: &str) -> Result<()> {
        let exhausted = match kind {
            "planning" => self.planning >= self.limits.planning,
            "schema" => self.schema >= self.limits.schema,
            "preflight" => {
                self.preflight >= self.limits.substantive - 1
                    || self.preflight + self.diagnostic >= self.limits.substantive
            }
            "diagnostic" => self.preflight + self.diagnostic >= self.limits.substantive,
            _ => false,
        };
        if exhausted {
            return Err(format!(
                "Adaptive {kind} allowance exhausted. Review the saved attempt."
            ));
        }
        Ok(())
    }
    pub fn request(&self, diagnostic: bool) -> Result<()> {
        if self.requests
            >= if diagnostic {
                self.limits.requests
            } else {
                self.limits.requests - 2
            }
        {
            return Err("Task request allowance exhausted for this stage.".into());
        }
        Ok(())
    }
}
pub(super) fn terminal_stage(error: &str, cancelled: bool) -> &'static str {
    if cancelled {
        "cancelled"
    } else if error.starts_with("Precision source hash changed") {
        "target_stale"
    } else if error.starts_with("Precision diagnostic")
        || error.starts_with("Precision correction must replace only")
    {
        "diagnostic_binding"
    } else if error
        == "The provider reached the output budget before finishing the structured proposal."
    {
        "output_limit"
    } else if matches!(
        error,
        "Provider stream disconnected."
            | "Provider request timed out."
            | "Could not communicate with the local provider."
    ) || error.starts_with("Provider returned HTTP ")
        || error.contains("configured time limit")
    {
        "infrastructure_failed"
    } else {
        "failed"
    }
}

pub(super) fn classify(error: &str) -> &'static str {
    if error.starts_with("Adaptive preflight allowance exhausted")
        || error.starts_with("Source preflight")
        || error.starts_with("Precision ")
        || error.starts_with("The proposed TypeScript change")
    {
        "preflight"
    } else if error.contains("schema")
        || error.contains("JSON")
        || error.contains("structured plan")
        || error.contains("repair response")
    {
        "schema"
    } else {
        "planning"
    }
}

pub(super) fn mark(db: &Connection, run: i64, number: u8, kind: &str) -> Result<()> {
    db.execute("UPDATE planning_attempts SET details=json_set(details,'$.retry',?3) WHERE run_id=?1 AND attempt=?2",rusqlite::params![run,number,kind]).map_err(sql)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn truncated_generation_is_distinct_from_transport_or_cancellation() {
        let truncated =
            "The provider reached the output budget before finishing the structured proposal.";
        assert_eq!(terminal_stage(truncated, false), "output_limit");
        assert_eq!(
            terminal_stage("Provider stream disconnected.", false),
            "infrastructure_failed"
        );
        assert_eq!(terminal_stage(truncated, true), "cancelled");
        assert_eq!(
            terminal_stage(
                "Precision diagnostic requires a nonempty single-line replacement.",
                false
            ),
            "diagnostic_binding"
        );
        assert_eq!(
            terminal_stage(
                "Precision source hash changed. Inspect the current file.",
                false
            ),
            "target_stale"
        );
        assert_eq!(
            terminal_stage("Source preflight: unknown module.", false),
            "failed"
        );
    }
    #[test]
    fn smaller_policy_preserves_reserved_capacity() {
        let limits = Limits {
            planning: 0,
            schema: 1,
            substantive: 1,
            requests: 3,
        }
        .validate()
        .unwrap();
        let used = Usage {
            limits,
            requests: 1,
            ..Default::default()
        };
        assert!(used.admit("planning").is_err());
        assert!(used.admit("preflight").is_err());
        assert!(used.admit("diagnostic").is_ok());
        assert!(used.request(false).is_err());
        assert!(used.request(true).is_ok());
        assert!(Limits {
            requests: 2,
            ..limits
        }
        .validate()
        .is_err());
    }
    #[test]
    fn stages_preserve_last_diagnostic_slot() {
        let used = Usage {
            planning: 2,
            schema: 2,
            preflight: 2,
            requests: 14,
            ..Default::default()
        };
        for kind in ["planning", "schema", "preflight"] {
            assert!(used.admit(kind).is_err());
        }
        assert!(used.request(false).is_err());
        assert!(used.request(true).is_ok());
        assert!(used.admit("diagnostic").is_ok());
        assert!(Usage {
            diagnostic: 1,
            ..used
        }
        .admit("diagnostic")
        .is_err());
    }
}

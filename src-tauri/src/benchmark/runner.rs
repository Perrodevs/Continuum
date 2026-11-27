use crate::{
    benchmark::{
        self,
        suite::{self, issue, Task},
        Attempt, Cell, Failure, Issue, Store,
    },
    execution::{runtime, sandbox},
    intelligence::resources,
};
use serde::Deserialize;
mod final_audit {
    use super::*;
    include!("final_audit.rs");
}
mod qualify {
    use super::*;
    include!("qualify.rs");
}
use std::path::{Path, PathBuf};

fn bench_files(task: &Task) -> Result<Fixture> {
    let f = fixture();
    for (name, file) in task.source.iter().chain(&task.evaluator) {
        fs::validate_path(name)?;
        let path = f.project.join(name);
        std::fs::create_dir_all(path.parent().ok_or("Missing fixture directory.")?)
            .map_err(|_| "Cannot create fixture directory.")?;
        std::fs::write(path, &file.text).map_err(|_| "Cannot materialize fixture.")?;
    }
    Ok(f)
}

fn bench_plan(f: &Fixture, actions: Vec<Value>) -> Result<Run> {
    let config = configure();
    let objective = Objective {
        text: "Work on the isolated Genesis Benchmark fixture.".into(),
        max_operations: 4,
        timeout_seconds: 120,
        corrections: 0,
        native_reads: false,
        previous_run: None,
        max_iterations: 2,
    };
    let (run, op, workspace) = begin(&f.db, f.session, &objective, &config)?;
    let _ = test_prompt(f, run, workspace, &config, &objective);
    commit_plan(&f.db, run, &op, &json!({"summary":"Apply the reviewed fixture change and verify in the offline guest",
        "steps":[{"title":"Evaluate the fixture","criteria":"Collect independent command evidence"}],"actions":actions}).to_string())?;
    grant(&f.db, f.workspace, true, true)?;
    set_mode(&f.db, run, "act")?;
    list(&f.db, f.session)?
        .into_iter()
        .find(|r| r.id == run)
        .ok_or("Benchmark plan has no recorded actions.".into())
}

fn command_action(command: &[String]) -> Value {
    json!({"tool":"propose_command","executable":command[0],"args":&command[1..],"working_directory":".","reason":"Frozen independent benchmark verification"})
}

fn bench_exec(
    f: &Fixture,
    task: &Task,
    proposal: &Proposal,
    assets: &Path,
    phase: &str,
    expected: Option<u32>,
) -> Result<(Value, String)> {
    resources::admit(&resources::sample(), false)?;
    let sandbox = sandbox::Manager::default();
    sandbox.configure(
        &f.db,
        sandbox::Limits {
            timeout_seconds: task.max_seconds as u16,
            ..Default::default()
        },
    )?;
    let paths = task
        .source
        .keys()
        .chain(task.evaluator.keys())
        .cloned()
        .chain(
            (!task.source.contains_key(&task.target) && f.project.join(&task.target).is_file())
                .then(|| task.target.clone()),
        )
        .collect::<Vec<_>>();
    let reviewed = command_inputs(&f.db, proposal.id, &proposal.digest, paths.clone())?;
    let snapshot = sandbox.prepare(
        &f.db,
        sandbox::Request {
            proposal: proposal.id,
            proposal_digest: proposal.digest.clone(),
            reviewed_fingerprint: reviewed.fingerprint,
            paths,
        },
    )?;
    let preview = runtime::preview(&f.db, &sandbox, &snapshot.id, expected)?;
    // The supervisor selected this fixed task. The evaluator commands and exact inputs are frozen.
    let id = runtime::approve(
        &f.db,
        &sandbox,
        assets,
        &snapshot.id,
        &preview.binding,
        expected,
    )?;
    runtime::Manager::default().start(&f.db, &sandbox, assets, &id)?;
    let history = serde_json::to_value(runtime::history(&f.db, f.session)?)
        .map_err(|_| "Cannot encode execution record.")?;
    let record = history
        .as_array()
        .and_then(|rows| rows.iter().find(|r| r["id"] == id))
        .ok_or("Missing recorded guest execution.")?;
    sandbox.discard(&f.db, &snapshot.id)?;
    let logs = format!(
        "{}\n{}",
        record["stdout"].as_str().unwrap_or(""),
        record["stderr"].as_str().unwrap_or("")
    );
    let diagnostics = if matches!(phase, "preflight" | "static") {
        logs.lines()
            .filter(|line| line.contains("error TS"))
            .take(4)
            .map(|line| line.chars().take(240).collect::<String>())
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let tap_tests = logs
        .lines()
        .find_map(|line| {
            line.strip_prefix("# tests ")
                .and_then(|n| n.parse::<u32>().ok())
        })
        .or_else(|| {
            logs.lines().find_map(|line| {
                line.strip_prefix("Ran ")?
                    .split_whitespace()
                    .next()?
                    .parse()
                    .ok()
            })
        });
    let proof = json!({"phase":phase,"execution":id,"journal":record["journal_id"],"command":record["command"],
        "snapshot":record["snapshot"],"bound_inputs":preview.fingerprint,"approval_binding":preview.binding,"limits":preview.limits, "profile":record["profile"],"duration_ms":record["duration_ms"],
        "exit_code":record["exit_code"],"state":record["state"],"cleanup":record["cleanup"],"truncated":record["truncated"],
        "verified":record["verified"],"expected_tests":record["expected_tests"],"observed_tests":record["observed_tests"],
        "discovered_tests":tap_tests,"diagnostics":diagnostics,"output_sha256":digest(&logs)});
    Ok((proof, logs))
}

fn fixture_error(error: &str) -> Issue {
    let e = error.to_ascii_lowercase();
    let category = if e.contains("memory pressure") {
        Failure::ResourceAdmissionRejection
    } else if e.contains("permission") || e.contains("approval") {
        Failure::PermissionDenial
    } else if e.contains("timeout") {
        Failure::Timeout
    } else {
        Failure::VerificationUnavailable
    };
    issue(category, "environment", error)
}

fn real_diagnostic(
    task: &Task,
    assets: &Path,
    attempt: &mut Attempt,
) -> std::result::Result<Option<String>, Issue> {
    let Some(code) = &task.diagnostic else {
        return Ok(None);
    };
    let operation = || -> Result<_> {
        let f = bench_files(task)?;
        let run = bench_plan(&f, vec![command_action(&task.commands[0])])?;
        bench_exec(&f, task, &run.proposals[0], assets, "preflight", None)
    };
    let (proof, logs) = operation().map_err(|e| fixture_error(&e))?;
    attempt.evidence.push(proof.clone());
    let prefix = format!("{}({},", task.target, task.line.unwrap_or_default());
    let witness = logs.lines().find(|raw| {
        raw.trim_start_matches("./").starts_with(&prefix) && raw.contains(&format!("error {code}:"))
    });
    if proof["cleanup"] != "verified"
        || proof["exit_code"].as_u64().is_none_or(|v| v == 0)
        || witness.is_none()
    {
        return Err(issue(
            Failure::VerificationUnavailable,
            "evaluator",
            "The guest did not reproduce the frozen compiler diagnostic and verified cleanup.",
        ));
    }
    Ok(witness.map(|s| s.chars().take(240).collect()))
}

fn candidate(task: &Task, variant: &str, raw: &str, attempt: &mut Attempt) -> Result<String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Literal {
        anchor: String,
        text: String,
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Replacement {
        text: String,
    }
    let (text, explicit_anchor) = if variant == "anchored" {
        let reply: Literal = serde_json::from_str(raw).map_err(|_| "Incorrect JSON schema.")?;
        attempt.anchor_dependent = true;
        (reply.text, Some(reply.anchor))
    } else {
        let reply: Replacement = serde_json::from_str(raw).map_err(|_| "Incorrect JSON schema.")?;
        (reply.text, None)
    };
    attempt.proposed_edits = 1;
    let existing = task.source.get(&task.target);
    let edits = match (variant, existing) {
        ("production_diagnostic", Some(file)) => {
            let verified = precision::DiagnosticTarget::reviewed(
                &task.target,
                &file.sha256,
                &file.text,
                task.line.ok_or("No allowed source location.")?,
            )
            .ok_or("Precision diagnostic was outside the supported statement scope.")?;
            let proposed = json!({"actions":[{"tool":"precision_edit","path":task.target,"expected":file.sha256,
                "edits":[{"op":"replace_diagnostic","text":text}]}]});
            let bound: Value = serde_json::from_str(&verified.bind(&proposed.to_string())?)
                .map_err(|_| "Invalid diagnostic binding.")?;
            let edit: precision::Edit =
                serde_json::from_value(bound["actions"][0]["edits"][0].clone())
                    .map_err(|_| "Invalid diagnostic edit.")?;
            vec![edit]
        }
        ("anchored" | "hash_bound", Some(file)) => {
            let line = task.line.ok_or("No allowed source location.")?;
            let anchor = file
                .text
                .lines()
                .nth(line - 1)
                .ok_or("No allowed source location.")?;
            if text.contains(['\n', '\r']) || text.is_empty() || text.len() > 512 {
                return Err("Expected a bounded replacement on the indicated line.".into());
            }
            let bound = if let Some(anchor) = explicit_anchor {
                anchor
            } else {
                precision::diagnostic_anchor(&file.text, line)
                    .ok_or("Precision anchor ambiguous or unavailable.")?
                    .into()
            };
            let edit = precision::Edit::ReplaceExact {
                anchor: bound.clone(),
                text,
            };
            // Apply the same scope policy to both variants after exercising the common matcher.
            let result = precision::render(1, &file.sha256, Some(&file.text), &[edit])?;
            if bound != anchor {
                return Err("Precision anchor differs from the permitted source location.".into());
            }
            return Ok(result);
        }
        ("standard", Some(file)) => vec![precision::Edit::ReplaceRange {
            first: 1,
            last: file.text.lines().count(),
            anchor: file.text.clone(),
            text,
        }],
        ("standard", None) => vec![precision::Edit::CreateFile { text }],
        _ => return Err("Missing benchmark edit target.".into()),
    };
    precision::render(
        1,
        existing.map_or("absent", |f| &f.sha256),
        existing.map(|f| f.text.as_str()),
        &edits,
    )
}

async fn bench_infer(
    task: &Task,
    variant: &str,
    diagnostic: Option<&str>,
    feedback: Option<&str>,
    config: &ModelConfig,
    attempt: &mut Attempt,
) -> std::result::Result<String, Issue> {
    let messages = suite::prompt(task, variant, diagnostic, feedback);
    let schema = suite::schema(variant);
    let mut budget = crate::context_budget::Budget::new(config.context_limit, config.output_limit);
    budget
        .verify(
            &Default::default(),
            &messages.to_string(),
            Default::default(),
        )
        .map_err(|e| issue(Failure::ContextExhaustion, "orchestration", &e))?;
    // The constrained response schema is sent out of band and is included in admission accounting.
    let cost = crate::tokenizer::Counter::default().count(&schema.to_string());
    if !budget.admits("response_schema", cost, 1024) {
        return Err(issue(
            Failure::ContextExhaustion,
            "orchestration",
            "The response schema exceeds the available budget.",
        ));
    }
    budget.charge("response_schema", cost);
    attempt.estimated_input = Some(budget.estimated_input);
    let sample = resources::sample();
    resources::admit(&sample, false)
        .map_err(|e| issue(Failure::ResourceAdmissionRejection, "environment", &e))?;
    let manager = ProviderManager::new()
        .map_err(|e| issue(Failure::ProviderFailure, "provider", &e.to_string()))?;
    attempt.resource = Some(sample);
    attempt.model_requests = 1;
    let start = Instant::now();
    let mut reported = crate::provider::ReportedUsage::default();
    let mut termination = None;
    let result = tokio::time::timeout(
        Duration::from_secs(task.max_seconds),
        manager.structured(
            config,
            messages,
            Some(schema),
            &mut reported,
            &mut termination,
        ),
    )
    .await;
    attempt.generation_ms = Some(start.elapsed().as_millis() as u64);
    attempt.termination = termination;
    let raw = match result {
        Ok(Ok((raw, usage))) => {
            reported = usage;
            Ok(raw)
        }
        Ok(Err(error)) => {
            let kind = if attempt.termination.as_deref() == Some("length")
                || error.contains("output budget")
            {
                Failure::OutputTruncation
            } else if error.contains("no structured proposal") {
                Failure::InvalidStructuredOutput
            } else {
                Failure::ProviderFailure
            };
            Err(issue(kind, "provider", &error))
        }
        Err(_) => Err(issue(
            Failure::Timeout,
            "provider",
            "The bounded model request reached its deadline.",
        )),
    };
    attempt.provider_input = reported.input;
    attempt.provider_output = reported.output;
    attempt.provider_reasoning = reported.reasoning;
    if let Some(first) = reported.first_content_ms {
        attempt
            .evidence
            .push(json!({"phase":"inference_observation","first_content_ms":first}));
    }
    candidate(task, variant, &raw?, attempt).map_err(|err| suite::classify_validation(&err))
}

fn check_hashes(
    f: &Fixture,
    task: &Task,
    candidate: &str,
    variant: Option<&suite::Mutation>,
) -> Result<()> {
    for (path, file) in task.source.iter().chain(&task.evaluator) {
        let changed = if path == &task.target {
            Some(digest(candidate))
        } else {
            variant
                .filter(|m| &m.path == path)
                .map(|m| digest(file.text.replace(&m.from_text, &m.to_text)))
        };
        if crate::integrity::digest_file(&f.project.join(path))?
            != changed.as_deref().unwrap_or(&file.sha256)
        {
            return Err("Fixture or independent evaluator hash changed.".into());
        }
    }
    if crate::integrity::digest_file(&f.project.join(&task.target))? != digest(candidate) {
        return Err("Edited target does not match the approved candidate.".into());
    }
    Ok(())
}

fn check_execution(
    proof: &Value,
    logs: &str,
    static_check: bool,
) -> std::result::Result<(), Issue> {
    if proof["state"] == "timed_out" {
        return Err(issue(
            Failure::Timeout,
            "environment",
            "The guest reached its bounded deadline.",
        ));
    }
    if proof["cleanup"] != "verified" || proof["exit_code"].is_null() || proof["truncated"] == true
    {
        return Err(issue(
            Failure::VerificationUnavailable,
            "evaluator",
            "Guest evidence is incomplete or cleanup is uncertain.",
        ));
    }
    if proof["verified"] == true {
        return Ok(());
    }
    if static_check {
        let mut failure = issue(
            Failure::CompilerFailure,
            "compiler",
            proof["diagnostics"][0]
                .as_str()
                .unwrap_or("Mandatory static check did not pass."),
        );
        if logs.contains("TS2307") || logs.contains("TS2688") || logs.contains("TS6053") {
            failure.secondary = Some(Failure::MissingDeclaration);
        }
        return Err(failure);
    }
    let assertion = logs.contains("ERR_ASSERTION") || logs.contains("AssertionError");
    let mut failure = issue(
        if assertion {
            Failure::IncorrectSemanticFix
        } else if proof["exit_code"] == 0 {
            Failure::IncompleteRequirementCoverage
        } else {
            Failure::RuntimeFailure
        },
        if assertion {
            "independent_assertion"
        } else {
            "runtime"
        },
        "The independent offline tests did not satisfy the acceptance criteria.",
    );
    if assertion {
        failure.secondary = Some(Failure::RuntimeFailure);
    }
    Err(failure)
}

fn evaluate(
    task: &Task,
    proposed: &str,
    assets: &Path,
    attempt: &mut Attempt,
    record: &mut impl FnMut(&Attempt) -> Result<()>,
) -> std::result::Result<(), Issue> {
    let f = bench_files(task).map_err(|e| fixture_error(&e))?;
    let file = task.source.get(&task.target);
    let edit = match file {
        Some(old) => {
            json!({"op":"replace_range","first":1,"last":old.text.lines().count(),"anchor":old.text,"text":proposed})
        }
        None => json!({"op":"create_file","text":proposed}),
    };
    let mut actions = vec![
        json!({"tool":"precision_edit","version":1,"path":task.target,
        "expected":file.map_or("absent",|f|&f.sha256),"edits":[edit],"reason":"Explicitly reviewed benchmark candidate"}),
    ];
    actions.extend(task.commands.iter().map(|c| command_action(c)));
    let plan = bench_plan(&f, actions).map_err(|e| suite::classify_validation(&e))?;
    let p = plan.proposals.first().ok_or_else(|| {
        issue(
            Failure::VerificationUnavailable,
            "evaluator",
            "Missing file proposal.",
        )
    })?;
    if p.path != task.target
        || p.after_hash.as_deref() != Some(&digest(proposed))
        || plan.proposals.len() != 3
    {
        return Err(issue(
            Failure::PermissionDenial,
            "scope_validation",
            "The exact approved file digest is not represented by the backend proposal.",
        ));
    }
    let actual = preview(&f.db, p.id).map_err(|e| fixture_error(&e))?;
    if actual.diff.as_deref().unwrap_or_default().is_empty() {
        return Err(issue(
            Failure::PermissionDenial,
            "scope_validation",
            "The backend did not generate a reviewable diff.",
        ));
    }
    decide(&f.db, p.id, &p.digest, "approve").map_err(|e| fixture_error(&e))?;
    apply(&f.db, p.id, &p.digest).map_err(|e| fixture_error(&e))?;
    attempt.accepted_edits = 1;
    let applied = preview(&f.db, p.id).map_err(|e| fixture_error(&e))?;
    attempt.evidence.push(json!({"phase":"file_approval","proposal_digest":p.digest,"checkpoint":applied.checkpoint_id,
        "before_sha256":p.before_hash,"after_sha256":p.after_hash,"observed_sha256":applied.observed_hash,"diff_sha256":digest(actual.diff.unwrap())}));
    record(attempt).map_err(|e| fixture_error(&e))?;
    check_hashes(&f, task, proposed, None).map_err(|e| fixture_error(&e))?;
    // Run both mandatory checks. TAP success cannot compensate for a nonzero compiler exit.
    let checks = [
        (1, "static", None),
        (2, "runtime", Some(task.minimum_tests)),
    ];
    let mut failed = None;
    for (i, phase, count) in checks {
        let (proof, logs) = bench_exec(&f, task, &plan.proposals[i], assets, phase, count)
            .map_err(|e| fixture_error(&e))?;
        if let Err(problem) = check_execution(&proof, &logs, i == 1) {
            if let Some(prior) = failed.as_mut() {
                let prior: &mut Issue = prior;
                prior.secondary = prior.secondary.or(Some(problem.category));
            } else {
                failed = Some(problem);
            }
        }
        attempt.evidence.push(proof);
        record(attempt).map_err(|e| fixture_error(&e))?;
    }
    check_hashes(&f, task, proposed, None).map_err(|e| fixture_error(&e))?;
    if let Some(failure) = failed {
        return Err(failure);
    }
    for mutant in &task.mutations {
        let variant = bench_files(task).map_err(|e| fixture_error(&e))?;
        let original = &task.source[&mutant.path].text;
        std::fs::write(
            variant.project.join(&mutant.path),
            original.replace(&mutant.from_text, &mutant.to_text),
        )
        .and_then(|_| std::fs::write(variant.project.join(&task.target), proposed))
        .map_err(|_| {
            issue(
                Failure::VerificationUnavailable,
                "evaluator",
                "Could not materialize a disposable mutation.",
            )
        })?;
        check_hashes(&variant, task, proposed, Some(mutant)).map_err(|e| fixture_error(&e))?;
        let run = bench_plan(&variant, vec![command_action(&task.commands[1])])
            .map_err(|e| fixture_error(&e))?;
        let (mut proof, logs) = bench_exec(
            &variant,
            task,
            &run.proposals[0],
            assets,
            "mutation",
            Some(task.minimum_tests),
        )
        .map_err(|e| fixture_error(&e))?;
        proof["mutation"] = json!(mutant.id);
        let result = if proof["verified"] == true {
            "survived"
        } else if proof["exit_code"] == 1
            && proof["cleanup"] == "verified"
            && proof["truncated"] == false
            && proof["discovered_tests"]
                .as_u64()
                .is_some_and(|n| n >= task.minimum_tests.into())
            && logs.contains("ERR_ASSERTION")
        {
            "detected"
        } else {
            "inconclusive"
        };
        proof["mutation_result"] = json!(result);
        attempt.evidence.push(proof);
        record(attempt).map_err(|e| fixture_error(&e))?;
        if result != "detected" {
            return Err(issue(
                if result == "survived" {
                    Failure::SurvivingMutation
                } else {
                    Failure::VerificationUnavailable
                },
                "mutation_evaluator",
                &format!("Independent behavior mutation {} was {result}.", mutant.id),
            ));
        }
    }
    Ok(())
}

#[test]
fn benchmark_edit_variants_enforce_scope_and_do_not_confuse_match_with_correctness() {
    let index = suite::index();
    let task = suite::load(index.tasks.iter().find(|t| t.id == "C01").unwrap(), false).unwrap();
    let mut receipt = Attempt::default();
    let err = candidate(
        &task,
        "anchored",
        r#"{"anchor":"nonexistent","text":"  return label(\"retry\");"}"#,
        &mut receipt,
    )
    .unwrap_err();
    assert_eq!(
        suite::classify_validation(&err).category,
        Failure::AnchorMismatch
    );
    assert!(receipt.anchor_dependent);
    let wrong = candidate(
        &task,
        "hash_bound",
        r#"{"text":"  return label(\"ready\");"}"#,
        &mut Attempt::default(),
    )
    .unwrap();
    assert!(wrong.contains("return label(\"ready\");"));
    assert!(candidate(
        &task,
        "hash_bound",
        r#"{"text":"  return label(\"retry\");","anchor":"untrusted"}"#,
        &mut Attempt::default()
    )
    .is_err());
    assert!(candidate(
        &task,
        "hash_bound",
        r#"{"text":"}\nexport default 1"}"#,
        &mut Attempt::default()
    )
    .is_err());
}

#[tokio::test]
#[ignore = "supervised benchmark; requires disposable run storage, pinned offline guest and explicit digest approval"]
async fn live_genesis_benchmark() {
    use fs2::FileExt;
    let env_path =
        |key| PathBuf::from(std::env::var_os(key).unwrap_or_else(|| panic!("Set {key}")));
    let root = env_path("CONTINUUM_BENCH_DIR");
    let assets = env_path("CONTINUUM_RUNTIME_DATA");
    let run = std::env::var("CONTINUUM_BENCH_RUN").expect("Provide a stable run name.");
    assert!(
        run.len() <= 80
            && !run.is_empty()
            && run.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    );
    std::fs::create_dir_all(&root).unwrap();
    let worker = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(root.join("worker.lock"))
        .unwrap();
    worker
        .try_lock_exclusive()
        .expect("Another supervised benchmark worker is active.");
    let model = std::env::var("CONTINUUM_LM_MODEL").expect("Provide an explicitly loaded model.");
    let revision = std::env::var("CONTINUUM_BENCH_MODEL_REVISION")
        .expect("Record the actual loaded model variant or revision.");
    let weights = std::env::var("CONTINUUM_BENCH_WEIGHTS_SHA256")
        .expect("Record the weight manifest SHA-256.");
    assert!(weights.len() == 64 && weights.bytes().all(|b| b.is_ascii_hexdigit()));
    let exact = std::env::var("CONTINUUM_BENCH_APPROVE").unwrap_or_default();
    let verify_only = std::env::var("CONTINUUM_BENCH_VERIFY_ONLY").as_deref() == Ok("1");
    let audit = std::env::var_os("CONTINUUM_BENCH_FINAL_AUDIT").map(|path| {
        final_audit::sealed_receipt(Path::new(&path)).expect("Independent qualification receipt")
    });
    let keys = std::env::var("CONTINUUM_BENCH_TASKS").unwrap_or_else(|_| "C01".into());
    let variants =
        std::env::var("CONTINUUM_BENCH_VARIANTS").unwrap_or_else(|_| "anchored,hash_bound".into());
    let held_out = std::env::var("CONTINUUM_BENCH_HOLDOUT_FREEZE").ok();
    let phase = if held_out.is_some() {
        "held_out"
    } else {
        "development"
    };
    let next_suite = std::env::var("CONTINUUM_BENCH_SUITE").is_ok_and(|s| s == "genesis-v1.1");
    let catalog_raw = if next_suite {
        benchmark::NEXT_INDEX
    } else {
        benchmark::INDEX
    };
    let catalog = suite::catalog(catalog_raw);
    let frozen = digest(catalog_raw);
    if next_suite && held_out.is_some() {
        qualify::admit_catalog(&catalog).expect("Qualify the replacement holdout before using it.");
    }
    // A held-out run is registered separately and needs a completed development checkpoint pinned by digest.
    if let Some(lock) = held_out.as_ref() {
        let frozen_reports = benchmark::report(&root).unwrap();
        let matching = frozen_reports.iter().find(|r| {
            r.configuration["partition"] == "development"
                && r.configuration["model"] == model
                && r.configuration["model_revision"] == revision
                && r.configuration["weights_sha256"] == weights
                && (r.configuration["suite_hash"] == frozen
                    || (next_suite && r.configuration["suite_hash"] == digest(benchmark::INDEX)))
                && digest(serde_json::to_vec(r).unwrap()) == *lock
        });
        let dev =
            matching.expect("Provide the digest of the matching finalized development report.");
        assert!(
            catalog
                .tasks
                .iter()
                .filter(|e| e.category != "held_out")
                .all(|e| dev.cells.iter().any(|c| c.task == e.id
                    && c.fixture_hash == e.sha256
                    && matches!(c.state.as_str(), "verified" | "failed"))),
            "Complete the frozen development panel before evaluating held-out tasks."
        );
        assert!(
            variants.split(',').count() == 1,
            "Freeze one candidate strategy for the held-out run."
        );
    }
    let config = json!({"suite":catalog.version,"model":model,"model_revision":revision,"weights_sha256":weights,"provider":"LM Studio","context":8192,"partition":phase,"suite_hash":frozen,
        "runtime":"Alpine 3.24.4 ARM64","hardware":std::env::consts::ARCH,
        "sampling":"LM Studio defaults, reasoning_effort none, JSON schema constrained","held_out_freeze":held_out,
        "planned_order":keys,"planned_variants":variants,
        "development_audit_sha256":audit.as_ref().map(|(hash,_)|hash),
        "qualification_sha256":(next_suite && held_out.is_some()).then(|| digest(benchmark::QUALIFICATION)),
        "runner_revision":digest(concat!(include_str!("runner.rs"),include_str!("suite.rs")))});
    let store = Store::open(&root, &run, &config).unwrap();
    if !verify_only {
        let providers = ProviderManager::new().unwrap();
        let inventory = providers
            .intelligence_catalog(crate::provider::ProviderKind::LmStudio)
            .await
            .unwrap();
        let loaded = inventory.iter().filter(|m| m.loaded).collect::<Vec<_>>();
        assert!(
            matches!(loaded.as_slice(), [m] if m.runtime_id.as_deref()==Some(&model) && m.loaded_context==Some(8192)),
            "Load only the exact recorded model at a verified 8,192-token context before dispatch."
        );
    }
    for (position, key) in keys.split(',').enumerate() {
        let entry = catalog
            .tasks
            .iter()
            .find(|t| t.id == key)
            .expect("Unknown task id");
        let task = suite::load_version(entry, held_out.is_some(), &catalog.version).unwrap();
        let audited = audit.as_ref().map(|(_, doc)| {
            final_audit::task_receipt(doc, entry).expect("Exact fixture must be qualified")
        });
        let mut strategies = if variants == "qualified" {
            vec![if task.line.is_some() {
                "hash_bound"
            } else {
                "standard"
            }]
        } else {
            variants.split(',').collect::<Vec<_>>()
        };
        if position % 2 != 0 && strategies.len() == 2 {
            strategies.reverse();
        }
        for variant in strategies {
            assert!(matches!(
                variant,
                "anchored" | "hash_bound" | "standard" | "production_diagnostic"
            ));
            if variant != "standard" && task.line.is_none() {
                continue;
            }
            let mut cell = Cell {
                task: key.into(),
                category: task.category.clone(),
                variant: variant.into(),
                state: "new".into(),
                fixture_hash: entry.sha256.clone(),
                attempts: Vec::new(),
                wall_ms: 0,
            };
            let mut pending = None;
            if let Some((saved, saved_candidate)) = store.load(&run, &cell).unwrap() {
                cell = saved;
                pending = saved_candidate;
            }
            if matches!(cell.state.as_str(), "verified" | "failed") {
                continue;
            }
            if matches!(cell.state.as_str(), "generating" | "verifying") {
                eprintln!("{key} {variant}: interrupted or active checkpoint needs review. No action replayed.");
                continue;
            }
            let start = Instant::now();
            if let Some(proposed) = pending {
                let hash = digest(&proposed);
                let approval = format!("{key}:{variant}:{hash}");
                if !exact.split(',').any(|bound| bound == approval) {
                    eprintln!("AWAITING REVIEW {approval}");
                    continue;
                }
                if resources::admit(&resources::sample(), false).is_err() {
                    benchmark::pause(&root, &run, true).unwrap();
                    eprintln!("RESOURCE PAUSE before reviewed verification {key} {variant}");
                    break;
                }
                let state = cell.state.clone();
                cell.state = "verifying".into();
                store.save(&run, &cell, Some(&proposed), &state).unwrap();
                let checkpoint = cell.clone();
                let mut record = |attempt: &Attempt| {
                    let mut saved = checkpoint.clone();
                    *saved.attempts.last_mut().expect("Outstanding verification") = attempt.clone();
                    store.save(&run, &saved, Some(&proposed), "verifying")
                };
                let attempt = cell.attempts.last_mut().expect("Outstanding verification");
                let check = evaluate(&task, &proposed, &assets, attempt, &mut record);
                attempt.verification_ms = Some(start.elapsed().as_millis() as u64);
                attempt.issue = check.err();
                cell.state = if attempt.issue.is_none() {
                    "verified"
                } else if cell.attempts.len() <= usize::from(task.correction_budget) {
                    "retry_ready"
                } else {
                    "failed"
                }
                .into();
                cell.wall_ms += start.elapsed().as_millis() as u64;
                store.save(&run, &cell, None, "verifying").unwrap();
                eprintln!(
                    "RESULT {key} {variant} {} {}",
                    cell.state,
                    json!(cell.attempts.last())
                );
                continue;
            }
            if verify_only {
                continue;
            }
            let sample = resources::sample();
            if resources::admit(&sample, false).is_err() {
                benchmark::pause(&root, &run, true).unwrap();
                eprintln!("RESOURCE PAUSE {key} {variant} {sample:?}");
                break;
            }
            let feedback = cell
                .attempts
                .last()
                .and_then(|a| a.issue.as_ref())
                .map(|i| i.detail.clone());
            let state = cell.state.clone();
            cell.state = "generating".into();
            let mut attempt = Attempt {
                resource: Some(sample),
                ..Default::default()
            };
            store.save(&run, &cell, None, &state).unwrap();
            let diagnostic = if let Some(receipt) = audited {
                let observed = receipt["preflight"].as_str().map(str::to_owned);
                if task.diagnostic.is_some() {
                    assert!(observed.is_some());
                    attempt.evidence.push(
                        json!({"phase":"audited_diagnostic","fixture_sha256":entry.sha256,
                        "execution":receipt["diagnostic_receipts"][0]["execution"]}),
                    );
                }
                Ok(observed)
            } else {
                real_diagnostic(&task, &assets, &mut attempt)
            };
            let result = match diagnostic {
                Ok(diagnostic) => {
                    let settings = ModelConfig {
                        model: model.clone(),
                        context_limit: 8192,
                        output_limit: Some(task.output_tokens),
                        ..Default::default()
                    };
                    bench_infer(
                        &task,
                        variant,
                        diagnostic.as_deref(),
                        feedback.as_deref(),
                        &settings,
                        &mut attempt,
                    )
                    .await
                }
                Err(problem) => Err(problem),
            };
            cell.wall_ms += start.elapsed().as_millis() as u64;
            let proposed = match result {
                Ok(text) => {
                    let hash = digest(&text);
                    attempt.result_hash = Some(hash.clone());
                    cell.state = "awaiting_review".into();
                    let before = task.source.get(&task.target).map_or("", |f| &f.text);
                    let diff = similar::TextDiff::from_lines(before, &text)
                        .unified_diff()
                        .header(&task.target, &task.target)
                        .to_string();
                    eprintln!("REVIEW {key}:{variant}:{hash}\n{diff}");
                    Some(text)
                }
                Err(problem) => {
                    attempt.issue = Some(problem);
                    cell.state = if cell.attempts.len() < usize::from(task.correction_budget) {
                        "retry_ready"
                    } else {
                        "failed"
                    }
                    .into();
                    None
                }
            };
            cell.attempts.push(attempt);
            store
                .save(&run, &cell, proposed.as_deref(), "generating")
                .unwrap();
            eprintln!(
                "RESULT {key} {variant} {} {}",
                cell.state,
                json!(cell.attempts.last())
            );
        }
    }
    let reports = benchmark::report(&root).unwrap();
    let data = reports.iter().find(|r| r.id == run).unwrap();
    eprintln!(
        "REPORT {} {}",
        digest(serde_json::to_vec(data).unwrap()),
        json!(data)
    );
}

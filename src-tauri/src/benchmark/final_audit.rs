// Deterministic controls for the original v1 development evaluators. Model requests never see this pack.
use std::collections::BTreeMap;

const AUDIT_PANEL: &str = include_str!("../../../benchmarks/genesis-final-audit/panel.json");
const AUDIT_CONTROLS: &str = include_str!("../../../benchmarks/genesis-final-audit/controls.json");

#[derive(Deserialize)]
struct Panel {
    matched: Vec<String>,
    comparison_additions: Vec<String>,
}

#[derive(Deserialize)]
struct Control {
    reference: String,
    negative: Option<String>,
}

fn audited_candidate(task: &Task, response: &str) -> Result<String> {
    if let Some(line) = task.line {
        let source = &task.source[&task.target].text;
        let original = source
            .lines()
            .nth(line - 1)
            .ok_or("Audit location is invalid.")?;
        let raw = json!({"anchor":original,"text":response});
        candidate(task, "anchored", &raw.to_string(), &mut Attempt::default())
    } else {
        candidate(
            task,
            "standard",
            &json!({"text":response}).to_string(),
            &mut Attempt::default(),
        )
    }
}

#[test]
fn final_audit_has_frozen_panel_and_no_visible_control_data() {
    let panel: Panel = serde_json::from_str(AUDIT_PANEL).unwrap();
    let controls: BTreeMap<String, Control> = serde_json::from_str(AUDIT_CONTROLS).unwrap();
    let catalog = suite::index();
    assert_eq!(
        (panel.matched.len(), panel.comparison_additions.len()),
        (14, 2)
    );
    assert_eq!(controls.len(), 16);
    for id in panel.matched.iter().chain(&panel.comparison_additions) {
        let task = suite::load(catalog.tasks.iter().find(|t| t.id == *id).unwrap(), false).unwrap();
        let expected = audited_candidate(&task, &controls[id].reference).unwrap();
        assert!(!suite::prompt(&task, "hash_bound", None, None)
            .to_string()
            .contains(&expected));
    }
}

fn run_commands(task: &Task, assets: &Path, index: usize) -> Result<(Value, String)> {
    let f = bench_files(task)?;
    let plan = bench_plan(&f, vec![command_action(&task.commands[index])])?;
    bench_exec(
        &f,
        task,
        &plan.proposals[0],
        assets,
        if index == 0 { "static" } else { "runtime" },
        (index == 1).then_some(task.minimum_tests),
    )
}

fn audit(entry: &suite::Entry, control: &Control, assets: &Path) -> Result<Value> {
    let task = suite::load(entry, false)?;
    let mut diagnostic = Attempt::default();
    let preflight = real_diagnostic(&task, assets, &mut diagnostic).map_err(|e| e.detail)?;
    let reference = audited_candidate(&task, &control.reference)?;
    let mut good = Attempt::default();
    evaluate(&task, &reference, assets, &mut good, &mut |_| Ok(())).map_err(|e| e.detail)?;
    let mut bad = Attempt::default();
    let mut baseline_static = None;
    let (failure, negative_hash) = if let Some(raw) = &control.negative {
        let negative = audited_candidate(&task, raw)?;
        let result = evaluate(&task, &negative, assets, &mut bad, &mut |_| Ok(()));
        (result.err(), digest(negative))
    } else {
        let (proof, logs) = run_commands(&task, assets, 0)?;
        check_execution(&proof, &logs, true).map_err(|e| e.detail)?;
        baseline_static = Some(proof);
        let (proof, logs) = run_commands(&task, assets, 1)?;
        let result = check_execution(&proof, &logs, false);
        bad.evidence.push(proof);
        (result.err(), task.source[&task.target].sha256.clone())
    };
    let expected_failure = if entry.id == "T01" {
        Failure::SurvivingMutation
    } else {
        Failure::IncorrectSemanticFix
    };
    if failure
        .as_ref()
        .is_none_or(|i| i.category != expected_failure)
    {
        return Err(format!(
            "Control did not fail for the intended reason: {failure:?}"
        ));
    }
    let supplemental = if entry.id == "S04" {
        let probe = audited_candidate(&task, "  return value === undefined ? fallback : value;")?;
        let mut attempt = Attempt::default();
        evaluate(&task, &probe, assets, &mut attempt, &mut |_| Ok(())).map_err(|e| e.detail)?;
        // Keep the frozen headers and add an independent assertion on a disposable evaluator copy.
        let mut strengthened = suite::load(entry, false)?;
        let (path, evidence) = strengthened
            .evaluator
            .iter_mut()
            .next()
            .ok_or("Missing evaluator.")?;
        assert_eq!(path, "evaluate.mjs");
        evidence
            .text
            .push_str("test('null uses the fallback', () => equal(total(null, 6), 6));\n");
        evidence.sha256 = digest(&evidence.text);
        strengthened.minimum_tests += 1;
        let mut strengthened_control = Attempt::default();
        evaluate(
            &strengthened,
            &reference,
            assets,
            &mut strengthened_control,
            &mut |_| Ok(()),
        )
        .map_err(|e| e.detail)?;
        let mut additional = Attempt::default();
        let disagreement = evaluate(&strengthened, &probe, assets, &mut additional, &mut |_| {
            Ok(())
        })
        .err()
        .ok_or("Supplemental null check did not catch the weak probe.")?;
        assert_eq!(disagreement.category, Failure::IncorrectSemanticFix);
        Some(
            json!({"finding":"The original S04 evaluator omits explicit null; an undefined-only fallback passed its frozen tests.",
            "frozen_probe":attempt.evidence,"separate_reference":strengthened_control.evidence,
            "separate_probe":additional.evidence}),
        )
    } else {
        None
    };
    Ok(
        json!({"id":entry.id,"fixture_sha256":entry.sha256,"status":"qualified_for_frozen_checks",
        "reference_sha256":digest(reference),"negative_sha256":negative_hash,"preflight":preflight,
        "diagnostic_receipts":diagnostic.evidence,"baseline_static":baseline_static,"reference":good.evidence,
        "negative":bad.evidence,"negative_issue":failure,"supplemental":supplemental}),
    )
}

#[test]
#[ignore = "Repeated Genesis final-audit controls require the signed Alpine runtime"]
fn offline_genesis_final_audit() {
    let panel: Panel = serde_json::from_str(AUDIT_PANEL).unwrap();
    let controls: BTreeMap<String, Control> = serde_json::from_str(AUDIT_CONTROLS).unwrap();
    let catalog = suite::index();
    let assets = PathBuf::from(std::env::var_os("CONTINUUM_RUNTIME_DATA").unwrap());
    let output = PathBuf::from(std::env::var_os("CONTINUUM_FINAL_AUDIT_OUTPUT").unwrap());
    let mut rows = Vec::new();
    for id in panel.matched.iter().chain(&panel.comparison_additions) {
        let entry = catalog.tasks.iter().find(|e| e.id == *id).unwrap();
        let row = audit(entry, &controls[id], &assets).unwrap_or_else(|e| panic!("{id}: {e}"));
        eprintln!("AUDITED {id}");
        rows.push(row);
        let report = json!({"status":if rows.len()==16{"completed"}else{"in_progress"},
            "panel_sha256":digest(AUDIT_PANEL),"controls_sha256":digest(AUDIT_CONTROLS),"tasks":rows});
        let temp = output.with_extension("writing");
        std::fs::write(&temp, serde_json::to_string_pretty(&report).unwrap() + "\n").unwrap();
        std::fs::rename(temp, &output).unwrap();
    }
}

pub(super) fn sealed_receipt(path: &Path) -> Result<(String, Value)> {
    let bytes = std::fs::read(path).map_err(|_| "Cannot read the exact audit receipt.")?;
    let report: Value =
        serde_json::from_slice(&bytes).map_err(|_| "Invalid audit receipt shape.")?;
    if report["status"] != "completed"
        || report["panel_sha256"] != digest(AUDIT_PANEL)
        || report["controls_sha256"] != digest(AUDIT_CONTROLS)
    {
        return Err("The audit receipt does not match the sealed control panel.".into());
    }
    Ok((digest(bytes), report))
}

pub(super) fn task_receipt<'a>(report: &'a Value, task: &suite::Entry) -> Result<&'a Value> {
    let mut rows = report["tasks"]
        .as_array()
        .ok_or("Missing evaluator controls.")?
        .iter()
        .filter(|row| {
            row["id"] == task.id
                && row["fixture_sha256"] == task.sha256
                && row["status"] == "qualified_for_frozen_checks"
        });
    let found = rows
        .next()
        .ok_or("The selected task is not independently qualified.")?;
    if rows.next().is_some() {
        return Err("Duplicate qualifying task receipt.".into());
    }
    Ok(found)
}

#[derive(Deserialize)]
struct S04Candidate {
    run: String,
    strategy: String,
    replacement: String,
    expected_hash: String,
}

#[test]
#[ignore = "rechecks the preserved historical S04 candidate in the offline guest"]
fn offline_genesis_historical_s04() {
    let catalog = suite::index();
    let entry = catalog.tasks.iter().find(|job| job.id == "S04").unwrap();
    let mut task = suite::load(entry, false).unwrap();
    let evaluator = task.evaluator.get_mut("evaluate.mjs").unwrap();
    evaluator
        .text
        .push_str("test('null uses fallback', () => equal(total(null, 6), 6));\n");
    evaluator.sha256 = digest(&evaluator.text);
    task.minimum_tests += 1;
    let assets = PathBuf::from(std::env::var_os("CONTINUUM_RUNTIME_DATA").unwrap());
    // The reference source remains independent of the supervisor's exact diff reviews.
    let mut candidates = [
        (
            "genesis-061-development",
            "anchored",
            "  return value === null || value === undefined ? fallback : value;",
            "ad7763d71d5f3d1fb65f1824ddd6096fd47fa329433bf36c1decbdc521744427",
        ),
        (
            "qwen-ab-final",
            "hash_bound",
            "return value ?? fallback;",
            "f46e83ac06a37084414be82733d6388f05f9694a88888b6b2b79909c0935281e",
        ),
    ]
    .into_iter()
    .map(|(run, strategy, replacement, expected_hash)| S04Candidate {
        run: run.into(),
        strategy: strategy.into(),
        replacement: replacement.into(),
        expected_hash: expected_hash.into(),
    })
    .collect::<Vec<_>>();
    if let Some(path) = std::env::var_os("CONTINUUM_FINAL_S04_CANDIDATES") {
        let copied: Vec<S04Candidate> =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert!(copied.len() <= 6);
        candidates.extend(copied);
    }
    for candidate in candidates {
        let content = audited_candidate(&task, &candidate.replacement).unwrap();
        let hash = digest(&content);
        assert_eq!(hash, candidate.expected_hash);
        let mut verification = Attempt::default();
        let result = evaluate(&task, &content, &assets, &mut verification, &mut |_| Ok(()));
        let outcome = match result {
            Ok(()) => "supplementally_verified",
            Err(error) if error.category == Failure::IncorrectSemanticFix => {
                "supplementally_failed"
            }
            Err(error) => panic!("Supplemental verification unavailable: {error:?}"),
        };
        let receipt = json!({"task":"S04","historical_run":candidate.run,"strategy":candidate.strategy,
            "candidate_sha256":hash,"status":outcome,"evidence":verification.evidence});
        eprintln!("ADJUDICATION {receipt}");
    }
}

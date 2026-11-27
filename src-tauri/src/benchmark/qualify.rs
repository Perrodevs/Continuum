// Used only by the supervised test worker. Reference bytes never enter a model request.
use std::collections::BTreeMap;

const CONTROLS: &str = include_str!("../../../benchmarks/genesis-v1.1/qualification-controls.json");

#[derive(Deserialize)]
struct Control {
    reference: suite::File,
    negative: suite::File,
}

pub(super) fn admit_catalog(catalog: &suite::Index) -> Result<()> {
    let report: Value = serde_json::from_str(benchmark::QUALIFICATION)
        .map_err(|_| "Invalid benchmark qualification receipt.")?;
    if report["status"] != "qualified"
        || report["index_sha256"] != digest(benchmark::NEXT_INDEX)
        || report["controls_sha256"] != digest(CONTROLS)
    {
        return Err("Qualification does not match the frozen suite and controls.".into());
    }
    let rows = report["tasks"]
        .as_array()
        .ok_or("Qualification rows are absent.")?;
    let held_out = catalog.tasks.iter().filter(|e| e.category == "held_out");
    for task in held_out {
        let count = rows
            .iter()
            .filter(|r| {
                r["id"] == task.id
                    && r["fixture_sha256"] == task.sha256
                    && r["status"] == "qualified"
            })
            .count();
        if count != 1 {
            return Err("The held-out task lacks one qualified, exact fixture receipt.".into());
        }
    }
    Ok(())
}

fn qualified_command(
    task: &Task,
    command: &[String],
    assets: &Path,
    phase: &str,
    tests: Option<u32>,
) -> Result<(Value, String)> {
    let fixture = bench_files(task)?;
    let plan = bench_plan(&fixture, vec![command_action(command)])?;
    bench_exec(&fixture, task, &plan.proposals[0], assets, phase, tests)
}

fn healthy_exit(record: &Value) -> bool {
    record["cleanup"] == "verified" && record["truncated"] == false && record["exit_code"].is_i64()
}

fn qualifying_checks(
    entry: &suite::Entry,
    task: &Task,
    control: &Control,
    assets: &Path,
) -> Result<Value> {
    let source = task
        .source
        .get(&task.target)
        .ok_or("Qualification requires an existing subject.")?;
    if control.reference.sha256 != digest(&control.reference.text)
        || control.negative.sha256 != digest(&control.negative.text)
        || [&source.sha256, &control.negative.sha256].contains(&&control.reference.sha256)
        || source.sha256 == control.negative.sha256
    {
        return Err(
            "Qualification control hashes must be distinct and match their sealed bytes.".into(),
        );
    }
    let (baseline_static, output) =
        qualified_command(task, &task.commands[0], assets, "preflight", None)?;
    if !healthy_exit(&baseline_static) {
        return Err("Baseline static evaluator has no trusted exit receipt.".into());
    }
    let baseline = if let Some(code) = &task.diagnostic {
        let location = format!(
            "{}({},",
            task.target,
            task.line.ok_or("Expected diagnostic needs a line.")?
        );
        if baseline_static["exit_code"] == 0
            || !output
                .lines()
                .any(|l| l.starts_with(&location) && l.contains(&format!("error {code}:")))
        {
            return Err(
                "Baseline compiler diagnostic does not match the frozen code and line.".into(),
            );
        }
        None
    } else {
        if baseline_static["verified"] != true {
            return Err("Baseline and evaluator syntax must be valid.".into());
        }
        let (proof, logs) = qualified_command(
            task,
            &task.commands[1],
            assets,
            "runtime",
            Some(task.minimum_tests),
        )?;
        if !healthy_exit(&proof)
            || check_execution(&proof, &logs, false)
                .err()
                .is_none_or(|e| e.category != Failure::IncorrectSemanticFix)
        {
            return Err(
                "The intended baseline defect did not reach an independent assertion.".into(),
            );
        }
        Some(proof)
    };
    let mut positive = Vec::new();
    for _ in 0..2 {
        let mut attempt = Attempt::default();
        evaluate(
            task,
            &control.reference.text,
            assets,
            &mut attempt,
            &mut |_| Ok(()),
        )
        .map_err(|e| e.detail)?;
        positive.push(attempt.evidence);
    }
    if positive.iter().any(|run| {
        run.iter()
            .find(|e| e["phase"] == "runtime")
            .is_none_or(|v| v["observed_tests"] != task.minimum_tests)
    }) {
        return Err(
            "Reference verification did not reproduce the exact expected test count.".into(),
        );
    }
    let mut negative = Attempt::default();
    let failed = evaluate(
        task,
        &control.negative.text,
        assets,
        &mut negative,
        &mut |_| Ok(()),
    )
    .err()
    .is_some_and(|e| e.category == Failure::IncorrectSemanticFix);
    if !failed
        || !negative
            .evidence
            .iter()
            .any(|e| e["phase"] == "static" && e["verified"] == true)
    {
        return Err(
            "Negative control must compile and fail an independent behavior assertion.".into(),
        );
    }
    Ok(
        json!({"id":entry.id,"fixture_sha256":entry.sha256,"status":"qualified","reference_sha256":control.reference.sha256,
        "negative_sha256":control.negative.sha256,"baseline_static":baseline_static,"baseline_runtime":baseline,
        "reference_runs":positive,"negative_run":negative.evidence}),
    )
}

#[test]
fn replacement_holdout_is_disjoint_scope_checked_and_reference_free() {
    let v1 = suite::index();
    let v11 = suite::catalog(benchmark::NEXT_INDEX);
    let controls: BTreeMap<String, Control> = serde_json::from_str(CONTROLS).unwrap();
    assert_eq!(v11.tasks.len(), 30);
    for entry in &v11.tasks {
        let held = entry.category == "held_out";
        let task = suite::load_version(entry, held, &v11.version).unwrap();
        if held {
            assert!(v1.tasks.iter().all(|e| e.id != entry.id));
            let control = &controls[&entry.id];
            let message = suite::prompt(&task, "standard", None, None).to_string();
            assert!(!message.contains(&control.reference.sha256));
            assert!(!message.contains(&control.negative.sha256));
            assert!(task.evaluator.keys().all(|name| !message.contains(name)));
            assert!(!task.source.contains_key("qualification-controls.json"));
        } else {
            assert!(v1
                .tasks
                .iter()
                .any(|e| e.id == entry.id && e.sha256 == entry.sha256));
        }
    }
    assert_eq!(controls.len(), 5);
}

#[test]
#[ignore = "deterministic qualification in the pinned offline guest"]
fn offline_genesis_v11_qualification() {
    let assets = PathBuf::from(
        std::env::var_os("CONTINUUM_RUNTIME_DATA").expect("Runtime profile directory"),
    );
    let v1 = suite::index();
    let old_h3 = suite::load(v1.tasks.iter().find(|e| e.id == "H03").unwrap(), true).unwrap();
    let old_h5 = suite::load(v1.tasks.iter().find(|e| e.id == "H05").unwrap(), true).unwrap();
    let (historical_ts, logs) =
        qualified_command(&old_h3, &old_h3.commands[0], &assets, "preflight", None).unwrap();
    assert!(
        healthy_exit(&historical_ts)
            && logs.contains("error TS2551:")
            && !logs.contains("error TS2339:")
    );
    let (historical_py, logs) = qualified_command(
        &old_h5,
        &[
            "python3".into(),
            "-I".into(),
            "-m".into(),
            "ast".into(),
            "test_evaluate.py".into(),
        ],
        &assets,
        "preflight",
        None,
    )
    .unwrap();
    assert!(
        healthy_exit(&historical_py)
            && historical_py["exit_code"] != 0
            && logs.contains("unterminated string")
    );
    let catalog = suite::catalog(benchmark::NEXT_INDEX);
    let controls: BTreeMap<String, Control> = serde_json::from_str(CONTROLS).unwrap();
    let mut cases = Vec::new();
    for entry in catalog.tasks.iter().filter(|e| e.category == "held_out") {
        let task = suite::load_version(entry, true, &catalog.version).unwrap();
        let case = qualifying_checks(entry, &task, &controls[&entry.id], &assets)
            .unwrap_or_else(|e| panic!("{}: {e}", entry.id));
        eprintln!("QUALIFIED {}", entry.id);
        cases.push(case);
    }
    assert_eq!(cases.len(), 5);
    let report = json!({"status":"qualified","suite":catalog.version,"index_sha256":digest(benchmark::NEXT_INDEX),
        "controls_sha256":digest(CONTROLS),"tasks":cases,
        "historical_regressions":{"H03":historical_ts,"H05":{"receipt":historical_py,"diagnostic":"unterminated string"}}});
    let output = PathBuf::from(
        std::env::var_os("CONTINUUM_QUALIFICATION_OUTPUT").expect("Disposable report destination"),
    );
    std::fs::write(
        output,
        serde_json::to_string_pretty(&report).unwrap() + "\n",
    )
    .unwrap();
}

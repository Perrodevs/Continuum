"""Aggregate terminal cells for the same sealed tasks and preserve exclusions and incomplete cells."""
import collections
import json
from pathlib import Path
import sys

INFRASTRUCTURE = {
    "resource_admission_rejection", "provider_failure", "verification_unavailable",
    "permission_denial", "timeout",
}
TARGETING = {"anchor_mismatch", "ambiguous_anchor", "stale_source_hash", "invalid_path"}


def verdict(cell, adjudication):
    attempts = cell["attempts"]
    issues = [
        label
        for item in attempts if item["issue"]
        for label in (item["issue"]["category"], item["issue"]["secondary"])
        if label
    ]
    frozen_verified = cell["state"] == "verified"
    decision = None
    if frozen_verified and cell["task"] == "S04":
        decision = adjudication[attempts[-1]["result_hash"]]
        if decision == "supplementally_failed":
            issues.append("incorrect_semantic_fix")
    verified = frozen_verified and decision != "supplementally_failed"
    terminal = cell["state"] in {"verified", "failed"}
    valid = terminal and not (INFRASTRUCTURE & set(issues))
    measures = {
        key: [attempt[key] for attempt in attempts if attempt.get(key) is not None]
        for key in ("provider_input", "provider_output", "generation_ms", "verification_ms")
    }
    return {
        "terminal": terminal,
        "valid": valid,
        "first_verified": verified and len(attempts) == 1,
        "verified": verified,
        "frozen_verified": frozen_verified,
        "supplemental_decision": decision,
        "issue_counts": dict(collections.Counter(issues)),
        "targeting_failures": sum(issue in TARGETING for issue in issues),
        "anchor_attempts": sum(attempt["anchor_dependent"] for attempt in attempts),
        "semantic_failures": issues.count("incorrect_semantic_fix"),
        "runtime_attempts": sum(
            any(e.get("phase") == "runtime" and type(e.get("exit_code")) is int
                and e.get("cleanup") == "verified" for e in attempt["evidence"])
            for attempt in attempts
        ),
        "requests": sum(attempt["model_requests"] for attempt in attempts),
        "corrections": max(0, sum(attempt["model_requests"] for attempt in attempts) - 1),
        "active_ms": cell["wall_ms"],
        "estimated_input": sum(attempt["estimated_input"] for attempt in attempts
                               if attempt.get("estimated_input") is not None),
        "first_content_ms": [e["first_content_ms"] for attempt in attempts
                             for e in attempt["evidence"] if e["phase"] == "inference_observation"],
        "terminations": dict(collections.Counter(attempt["termination"] for attempt in attempts
                                                 if attempt.get("termination"))),
        **{key: sum(values) if values else None for key, values in measures.items()},
    }


def summary(cells):
    valid = [cell for cell in cells if cell["valid"]]
    successes = sum(cell["verified"] for cell in valid)
    category = "unavailable"
    if valid:
        category = (
            "consistent success" if successes == len(valid)
            else "intermittent" if successes else "consistent failure"
        ) if len(valid) >= 2 else "single valid observation"
    totals = {}
    for key in ("targeting_failures", "anchor_attempts", "semantic_failures", "runtime_attempts",
                "requests", "corrections", "estimated_input", "provider_input",
                "provider_output", "active_ms"):
        values = [cell[key] for cell in valid if cell[key] is not None]
        totals[key] = sum(values) if values else None
    return {"registered": len(cells), "valid": len(valid),
            "first": sum(cell["first_verified"] for cell in valid), "final": successes,
            "frozen_final": sum(cell["frozen_verified"] for cell in valid), "failed": len(valid) - successes, "variability": category, **totals}


def load_run(path):
    path = Path(path)
    if not path.is_file():
        return None
    if path.suffix == ".log":
        lines = [line for line in path.read_text().splitlines() if line.startswith("REPORT ")]
        if not lines:
            return None
        return json.loads(lines[-1].split(" ", 2)[2])
    return json.loads(path.read_text())


def build(manifest):
    decisions = {}
    for row in json.loads(Path(manifest["s04_adjudication"]).read_text())["candidates"]:
        key = row["candidate_sha256"]
        status = row["status"]
        if status not in {"supplementally_verified", "supplementally_failed"}:
            raise ValueError(f"Invalid supplemental verdict for {key}: {status}")
        if key in decisions and decisions[key] != status:
            raise ValueError(f"Conflicting supplemental verdicts for {key}")
        decisions[key] = status
    items = []
    missing = []
    for row in manifest["reports"]:
        run = load_run(row["path"])
        if run is None:
            if not row.get("planned"):
                raise FileNotFoundError(row["path"])
            missing.append(row["path"])
            continue
        assert run["configuration"]["context"] == 8192, run["id"]
        assert run["configuration"]["weights_sha256"] == manifest["weight_hashes"][row["label"]], run["id"]
        for cell in run["cells"]:
            if cell["task"] in row.get("tasks", manifest["task_hashes"]) and cell["variant"] in row["variants"]:
                assert cell["fixture_hash"] == manifest["task_hashes"][cell["task"]], cell["task"]
                items.append({
                    "task": cell["task"], "run": run["id"], "configuration": row["label"],
                    "mechanism": cell["variant"], "fixture_sha256": cell["fixture_hash"],
                    "study": row["study"], **verdict(cell, decisions),
                })
    rows = []
    for study in dict.fromkeys(row["study"] for row in items):
        for task in manifest["task_hashes"]:
            for configuration in dict.fromkeys(row["configuration"] for row in items if row["study"] == study):
                for mechanism in ("anchored", "hash_bound", "standard", "production_diagnostic"):
                    cells = [row for row in items if
                             (row["study"], row["task"], row["configuration"], row["mechanism"])
                             == (study, task, configuration, mechanism)]
                    if cells:
                        rows.append({"study": study, "task": task, "configuration": configuration,
                                     "mechanism": mechanism, **summary(cells), "runs": cells})
    paired = collections.defaultdict(list)
    configurations = list(manifest["weight_hashes"])
    if len(configurations) == 2:
        for task in manifest["task_hashes"]:
            groups = [
                [item for item in items if item["study"] == "coding" and item["task"] == task
                 and item["configuration"] == name and item["valid"]]
                for name in configurations
            ]
            size = min(3, *(len(group) for group in groups))
            for name, group in zip(configurations, groups):
                paired[name].extend(group[:size])
    coding = {name: [row for row in items if row["study"] == "coding"
                     and row["configuration"] == name] for name in configurations}

    def grouped(groups):
        return {name: {"unique_tasks": len({item["task"] for item in groups[name] if item["valid"]}),
                       **summary(groups[name])} for name in configurations}

    return {"panel": manifest["panel"], "rows": rows, "missing_planned_reports": missing,
            "coding_observed": grouped(coding), "coding_matched": grouped(paired)}


def render(document):
    lines = ["# Genesis 009 · per-task variability", "", document["panel"], "",
             "Only terminal comparable cells enter the rates. The JSON preserves attempted and excluded runs.",
             "Each task remains one task across repeated observations.",
             "Final counts incorporate the separate null-case adjudication for every frozen S04 success.", "",
             "| Study | Task | Configuration | Mechanism | First / valid | Final / valid | Failed | Targeting | Semantic | Corrections | Input / output | Active s | Variability |",
             "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"]
    show = lambda value: value if value is not None else "—"
    for row in document["rows"]:
        valid = row["valid"]
        columns = [row["study"], row["task"], row["configuration"], row["mechanism"],
                   f"{row['first']}/{valid}", f"{row['final']}/{valid}", row["failed"],
                   show(row["targeting_failures"]), show(row["semantic_failures"]), show(row["corrections"]),
                   f"{show(row['provider_input'])} / {show(row['provider_output'])}",
                   f"{row['active_ms']/1000:.2f}" if row["active_ms"] is not None else "—", row["variability"]]
        lines.append("| " + " | ".join(map(str, columns)) + " |")
    lines.extend(["", "## All observed deployment cells", "",
        "This table shows coverage. Compare success rates only in the balanced subset below.", "",
        "| Configuration | Distinct tasks | Valid observations | First verified | Final verified |",
        "| --- | ---: | ---: | ---: | ---: |"])
    for name, values in document["coding_observed"].items():
        lines.append(f"| {name} | {values['unique_tasks']} | {values['valid']} | {values['first']} | {values['final']} |")
    lines.extend(["", "## Balanced deployment comparison", "",
        "Pairing retains up to three valid observations per task in recorded run order, with equal counts for both configurations.", "",
        "| Configuration | Distinct tasks | Observations | First verified | Final verified |",
        "| --- | ---: | ---: | ---: | ---: |"])
    for name, values in document["coding_matched"].items():
        lines.append(f"| {name} | {values['unique_tasks']} | {values['valid']} | {values['first']} | {values['final']} |")
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    data = build(json.loads(Path(sys.argv[1]).read_text()))
    output = Path(sys.argv[2])
    output.with_suffix(".json").write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    output.with_suffix(".md").write_text(render(data), encoding="utf-8")

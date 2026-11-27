"""Export the supervisor's REPORT record as JSON and Markdown."""
import json
import sys
from pathlib import Path


def ratio(valid, total):
    return f"{valid}/{total} ({100 * valid / total:.1f}%)" if total else "unavailable"


def main(log, destination):
    report_lines = [
        row for row in Path(log).read_text(encoding="utf-8").splitlines()
        if row.startswith("REPORT ")
    ]
    if not report_lines:
        raise SystemExit("No completed report checkpoint in the worker log.")
    _, checkpoint, document = report_lines[-1].split(" ", 2)
    report = json.loads(document)
    body = [
        f"# Genesis Benchmark · {report['id']}",
        "",
        f"Suite {report['suite']} · checkpoint SHA-256 `{checkpoint}`.",
        "",
        "## Recorded configuration",
        "",
    ]
    body.extend(f"- {key.replace('_', ' ')} = {value}" for key, value in report["configuration"].items())
    body.extend([
        "", "## Aggregate evidence", "",
        "| Variant | First attempt | Final verified | Anchor failures / anchor-dependent attempts | Tasks with anchor failure | Semantic failures / runtime-evaluated fixes | Requests | Estimated input | Reported input / output | Active seconds |",
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |",
    ])
    def optional(value):
        return "unavailable" if value is None else value
    for metric in report["metrics"]:
        count = metric["evaluated_tasks"]
        columns = [
            metric["variant"], ratio(metric["first_success"], count),
            ratio(metric["final_success"], count), ratio(metric["anchor_failures"], metric["anchor_attempts"]),
            ratio(metric["tasks_with_anchor_failures"], count),
            ratio(metric["semantic_failures"], metric["evaluated_fixes"]), metric["model_requests"],
            optional(metric["estimated_input"]),
            f"{optional(metric['reported_input'])} / {optional(metric['reported_output'])}",
            f"{metric['wall_ms'] / 1000:.3f}",
        ]
        body.append("| " + " | ".join(map(str, columns)) + " |")
    body.extend([
        "", "## Task outcomes", "",
        "| Task | Variant | Status | Attempts to green | Requests | Latest failure | Mandatory static / runtime | Mutation verdicts |",
        "| --- | --- | --- | --- | --- | --- | --- | --- |",
    ])
    for cell in report["cells"]:
        attempts = cell["attempts"]
        last = attempts[-1] if attempts else {}
        receipts = {entry["phase"]: entry.get("exit_code") for entry in last.get("evidence", [])}
        mutations = [
            f"{entry['mutation']} {entry['mutation_result']}" for entry in last.get("evidence", [])
            if "mutation_result" in entry
        ]
        columns = [
            cell["task"], cell["variant"], cell["state"],
            sum(entry["model_requests"] for entry in attempts) if cell["state"] == "verified" else "unavailable",
            sum(entry["model_requests"] for entry in attempts),
            (last.get("issue") or {}).get("category", "—"),
            f"{optional(receipts.get('static'))} / {optional(receipts.get('runtime'))}",
            ", ".join(mutations) or "—",
        ]
        body.append("| " + " | ".join(map(str, columns)) + " |")
    body.extend([
        "", "Rates use terminal, evaluated cells. Timing excludes pauses and review time.",
        "Provider token sums use available receipts only. See JSON for coverage and individual observations.",
        "No held-out score is implied by a development report.", "",
    ])
    destination = Path(destination)
    destination.with_suffix(".json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    destination.with_suffix(".md").write_text("\n".join(body), encoding="utf-8")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("Usage: export-report.py WORKER_LOG OUTPUT_PREFIX")
    main(sys.argv[1], sys.argv[2])

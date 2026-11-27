import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import IntelligenceInspector from "./IntelligenceInspector";

type Entry = { id: string; category: string; difficulty: string; language: string };
type Catalog = { version: string; tasks: Entry[] };
type Issue = { category: string; origin: string; detail: string; secondary: string | null };
type Attempt = {
  issue: Issue | null;
  estimated_input: number | null;
  provider_input: number | null;
  provider_output: number | null;
  generation_ms: number | null;
  verification_ms: number | null;
  termination: string | null;
  resource: { pressure: string; physical_bytes: number | null; swap_used_bytes: number | null } | null;
  result_hash: string | null;
  evidence: { phase: string; exit_code?: number; duration_ms?: number; observed_tests?: number; cleanup?: string; diagnostics?: string[] }[];
};
type Cell = { task: string; category: string; variant: string; state: string; fixture_hash: string; attempts: Attempt[] };
type Metrics = {
  variant: string; evaluated_tasks: number; first_success: number; final_success: number;
  anchor_failures: number; anchor_attempts: number; tasks_with_anchor_failures: number;
  semantic_failures: number; evaluated_fixes: number; model_requests: number;
  estimated_input: number | null; reported_input: number | null; reported_output: number | null; wall_ms: number;
};
type Report = {
  id: string; suite: string; paused: boolean; cells: Cell[]; metrics: Metrics[];
  configuration: { model: string; model_revision: string; context: number; runtime: string; partition: string };
};

const label = (value: string) => value.replaceAll("_", " ");
const duration = (ms: number | null) => ms == null ? "Unavailable" : `${(ms / 1000).toFixed(2)} s`;
const value = (n: number | null) => n?.toLocaleString() ?? "Unavailable";
const ratio = (n: number, total: number) => total ? `${n}/${total} (${Math.round(n * 100 / total)}%)` : "Unavailable";

function download(report: Report) {
  const url = URL.createObjectURL(new Blob([JSON.stringify(report, null, 2)], { type: "application/json" }));
  const link = document.createElement("a");
  link.href = url;
  link.download = `genesis-${report.id}.json`;
  link.click();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}

export default function BenchmarkPanel() {
  const [catalog, setCatalog] = useState<Catalog>();
  const [reports, setReports] = useState<Report[]>([]);
  const [selected, setSelected] = useState("");
  const [error, setError] = useState("");
  const [pending, setPending] = useState(false);
  useEffect(() => {
    let alive = true;
    const load = () => void invoke<Report[]>("benchmark_reports").then((result) => {
      if (alive) { setReports(result); setError(""); }
    }).catch((reason: unknown) => { if (alive) setError(String(reason)); });
    void invoke<Catalog>("benchmark_index").then((result) => { if (alive) setCatalog(result); })
      .catch((reason: unknown) => { if (alive) setError(String(reason)); });
    load();
    const tick = window.setInterval(load, 2500);
    return () => { alive = false; window.clearInterval(tick); };
  }, []);
  const run = reports.find((report) => report.id === selected) ?? reports[0];
  const tasks = catalog?.tasks.filter((entry) => entry.category !== "held_out") ?? [];
  const heldOut = catalog?.tasks.filter((entry) => entry.category === "held_out").length;
  const counts = new Map<string, number>();
  for (const task of tasks) counts.set(task.category, (counts.get(task.category) ?? 0) + 1);
  const active = run?.cells.filter((cell) => ["generating", "verifying", "awaiting_review", "retry_ready"].includes(cell.state)) ?? [];
  const finished = run?.cells.filter((cell) => ["verified", "failed"].includes(cell.state)).length;
  async function togglePause(report: Report) {
    setPending(true);
    try {
      await invoke("benchmark_pause", { run: report.id, paused: !report.paused });
      setReports(await invoke<Report[]>("benchmark_reports"));
    } catch (reason) {
      setError(String(reason));
    } finally {
      setPending(false);
    }
  }
  return <section className="benchmark-panel">
    <header><h1>Genesis Benchmark</h1><p>{catalog ? `${catalog.version} · ${catalog.tasks.length} frozen tasks` : "Loading the fixture catalog…"}</p></header>
    {error && <p role="alert">{error}</p>}
    <IntelligenceInspector />
    <div className="benchmark-counts">
      {[...counts].map(([category, count]) => <span key={category}>{label(category)} <strong>{count}</strong></span>)}
      {heldOut != null && <span>held-out <strong>{heldOut}</strong></span>}
    </div>
    {!run ? <p className="benchmark-empty">No local benchmark checkpoint. Start a supervised run using the Genesis Benchmark guide, then open this inspector to review its evidence.</p> : <>
      <div className="benchmark-controls">
        <label>Recorded run <select value={run.id} onChange={(event) => setSelected(event.target.value)}>
          {reports.map((report) => <option key={report.id}>{report.id}</option>)}
        </select></label>
        <button disabled={pending} onClick={() => void togglePause(run)}>{run.paused ? "Allow worker to resume" : "Pause at next checkpoint"}</button>
        <button onClick={() => download(run)}>Export JSON</button>
      </div>
      <p>{run.configuration.model} · {run.configuration.model_revision} · {value(run.configuration.context)} tokens · {run.configuration.runtime}</p>
      <p>{label(run.configuration.partition)} · {finished}/{run.cells.length} registered cells evaluated · {run.paused ? "Paused" : "Worker dispatch enabled"}</p>
      {active.length > 0 && <p>Pending work · {active.map((cell) => `${cell.task} ${label(cell.variant)} (${label(cell.state)})`).join(", ")}</p>}
      <div className="benchmark-table"><table>
        <caption>A/B comparison</caption>
        <thead><tr><th>Configuration</th><th>First attempt</th><th>Final verified</th><th>Anchor failures / attempts</th><th>Affected tasks</th><th>Semantic failures / evaluated fixes</th><th>Input / output</th><th>Active time</th></tr></thead>
        <tbody>{run.metrics.map((m) => <tr key={m.variant}><th>{label(m.variant)}</th>
          <td>{ratio(m.first_success, m.evaluated_tasks)}</td><td>{ratio(m.final_success, m.evaluated_tasks)}</td>
          <td>{ratio(m.anchor_failures, m.anchor_attempts)}</td><td>{ratio(m.tasks_with_anchor_failures, m.evaluated_tasks)}</td>
          <td>{ratio(m.semantic_failures, m.evaluated_fixes)}</td>
          <td>{value(m.reported_input)} / {value(m.reported_output)}<br /><small>{value(m.estimated_input)} estimated input</small></td><td>{duration(m.wall_ms)}</td>
        </tr>)}</tbody>
      </table></div>
      <h2>Task evidence</h2>
      {run.cells.map((cell) => <details key={`${cell.task}-${cell.variant}`} className="benchmark-task">
        <summary>{cell.task} · {label(cell.category)} · {label(cell.variant)} · {label(cell.state)}</summary>
        <p className="benchmark-hash">Fixture SHA-256 {cell.fixture_hash}</p>
        {cell.attempts.map((attempt, index) => <div key={index}>
          <h3>Attempt {index + 1}</h3>
          {attempt.issue && <p>{label(attempt.issue.category)} · {label(attempt.issue.origin)} · {attempt.issue.detail}{attempt.issue.secondary && ` · ${label(attempt.issue.secondary)}`}</p>}
          <p>{value(attempt.estimated_input)} estimated input · {value(attempt.provider_input)} reported input · {value(attempt.provider_output)} reported output · finish {attempt.termination ?? "unavailable"}</p>
          <p>Generation {duration(attempt.generation_ms)} · verification {duration(attempt.verification_ms)} · memory pressure {attempt.resource?.pressure ?? "unavailable"}</p>
          {attempt.result_hash && <p className="benchmark-hash">Candidate SHA-256 {attempt.result_hash}</p>}
          {attempt.evidence.map((receipt, n) => <div key={n}>
            <p>{label(receipt.phase)} · exit {receipt.exit_code ?? "unavailable"} · tests {receipt.observed_tests ?? "unavailable"} · cleanup {receipt.cleanup ?? "unavailable"}</p>
            {receipt.diagnostics?.map((diagnostic) => <pre key={diagnostic}>{diagnostic}</pre>)}
          </div>)}
        </div>)}
      </details>)}
    </>}
  </section>;
}

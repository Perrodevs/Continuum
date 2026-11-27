import { useState } from "react";
import { api, type AgentRun } from "./api";

export function VerificationInspector({run, busy, perform}: {
  run: AgentRun; busy: boolean; perform: (action: () => Promise<unknown>) => Promise<void>;
}) {
  const [observation, setObservation] = useState("");
  const [mutation, setMutation] = useState(false);
  const report = run.verification;
  if (!report?.checks.length) return null;
  const independentlyReviewed = report.checks.some(check => !!check.review);
  return <details className="card stack" open={report.status === "correction_required" || undefined}>
    <summary>Verification Inspector · {report.status.replaceAll("_", " ")}</summary>
    {run.diagnostics.length>0 && <details><summary>Diagnostic evidence</summary>{run.diagnostics.map(d=><div key={d.id}><p className="subtle path">{d.location ? `${d.location.file}:${d.location.line}:${d.location.column} · ${d.location.code} · ${d.location.sha256}` : "Runtime diagnostic"} · {d.execution}</p><pre className="agent-code">{d.observed}</pre></div>)}</details>}
    {report.checks.map((check, index) => <details className="records" key={index}>
      <summary>{check.title} · {check.required ? "Mandatory" : "Optional"} · {check.status.replaceAll("_", " ")}</summary>
      {check.command && <p className="subtle path">{[check.command.executable, ...check.command.args].join(" ")}</p>}
      {check.status === "awaiting_approval" && check.command && <p className="subtle">Review the current snapshot and approve the exact command in Terminal.</p>}
      {check.diagnostics.length > 0 && <pre className="agent-code">{check.diagnostics.join("\n")}</pre>}
      {check.evidence && <>
        <p className="subtle">Exit {check.evidence.exit_code ?? "—"} · {check.evidence.duration_ms ?? "—"} ms · {check.evidence.finished_at ?? "No finish recorded"}</p>
        <p className="subtle path">Execution {check.evidence.id} · Journal {check.evidence.journal ?? "—"} · Checkpoint {check.evidence.checkpoint ?? "—"}</p>
        <p className="subtle path">Approval binding {check.evidence.approval}</p>
        {check.evidence.receipt && <details><summary>Toolchain and reviewed input hashes</summary>
          <p className="subtle">{check.evidence.receipt.guest} · Toolchain {check.evidence.receipt.toolchain} · Runtime {check.evidence.receipt.runtime}</p>
          <ul>{check.evidence.receipt.manifest.files.map(file => <li className="subtle path" key={file.path}>{file.path} · {file.sha256}</li>)}</ul>
          {!!check.evidence.artifacts.length && <p className="subtle path">Artifacts {check.evidence.artifacts.join(", ")}</p>}
        </details>}
      </>}
      {check.review && <p className="subtle path">Journal {check.review.journal} · Checkpoint {check.review.checkpoint}</p>}
    </details>)}
    {report.review_ready && !independentlyReviewed && <form className="stack" onSubmit={event => {
      event.preventDefault();
      void perform(async () => { await api.agentVerificationReview(run.id, observation, mutation); setObservation(""); setMutation(false); });
    }}>
      <label>Independent verification observation
        <textarea value={observation} onChange={event => setObservation(event.target.value)} minLength={12} maxLength={320} required />
      </label>
      <label className="inline-actions"><input type="checkbox" checked={mutation} onChange={e=>setMutation(e.target.checked)} />A reviewed mutation survived the isolated tests</label>
      <button type="submit" className="button self-start" disabled={busy}>Record independent review</button>
    </form>}
  </details>;
}

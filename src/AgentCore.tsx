import { useEffect, useRef, useState, type FormEvent } from "react";
import { ChangeSets, TaskGraph, TerminalPanel } from "./ExecutionPanels";
import { api, type AgentProposal, type AgentRun, type ModelConfig } from "./api";

const activePlanning = ["analyzing", "planning"];

export default function AgentCore({ session, workspace, config, changed }: {
  session: number; workspace: number; config: ModelConfig; changed: () => void;
}) {
  const [runs, setRuns] = useState<AgentRun[]>([]);
  const [objective, setObjective] = useState("");
  const [limit, setLimit] = useState(4);
  const [timeout, setTimeoutSeconds] = useState(100);
  const [busy, setBusy] = useState(false);
  const [planning, setPlanning] = useState(false);
  const [error, setError] = useState("");
  const [evidence, setEvidence] = useState("");
  const [preview, setPreview] = useState<AgentProposal | null>(null);
  const previewHeading = useRef<HTMLDivElement>(null);
  const [split, setSplit] = useState(false);
  const [grantConfirm, setGrantConfirm] = useState(false);
  const [savedConfirm, setSavedConfirm] = useState<number | null>(null);
  const [iterations, setIterations] = useState(4);
  const [previousRun, setPreviousRun] = useState<number | null>(null);
  const [nativeReads, setNativeReads] = useState(false);
  const [tool, setTool] = useState("list_directory");
  const [argument, setArgument] = useState(".");
  const [toolOutput, setToolOutput] = useState("");
  const run = runs[0];
  const historic = runs.slice(1);

  useEffect(() => {
    let disposed = false;
    let sequence = 0;
    async function poll() {
      const previous = ++sequence;
      try {
        const found = await api.agentRuns(session);
        if (!disposed && previous === sequence) setRuns(found);
      } catch (reason) {
        if (!disposed) setError(String(reason));
      }
    }
    void poll();
    const timer = window.setInterval(poll, planning ? 350 : 1800);
    return () => { disposed = true; window.clearInterval(timer); };
  }, [session, planning]);

  useEffect(() => {
    if (!preview) return;
    previewHeading.current?.scrollIntoView({ block: "nearest" });
    previewHeading.current?.focus({ preventScroll: true });
  }, [preview?.id]);

  async function perform(work: () => Promise<unknown>) {
    setBusy(true);
    setError("");
    try { await work(); changed(); }
    catch (reason) { setError(String(reason)); }
    finally {
      try { setRuns(await api.agentRuns(session)); }
      catch (reason) { setError(String(reason)); }
      setBusy(false);
    }
  }

  async function propose(e: FormEvent) {
    e.preventDefault();
    setPlanning(true);
    setError("");
    setPreview(null);
    try {
      await api.agentPlan(session, { text: objective, max_operations: limit, timeout_seconds: timeout, native_reads: nativeReads, previous_run: previousRun, max_iterations: iterations }, config);
      setPreviousRun(null);
      changed();
    } catch (reason) { setError(String(reason)); }
    finally {
      setPlanning(false);
      try { setRuns(await api.agentRuns(session)); }
      catch (reason) { setError(String(reason)); }
    }
  }

  const ready = !run || ["completed", "failed", "cancelled"].includes(run.state);
  const inApproval = run?.state === "awaiting_approval";
  const canChangeMode = inApproval || run?.state === "paused" || run?.state === "completed";
  const canApprove = inApproval && run?.mode === "act" && run.can_write;
  const previewReserved = run?.change_sets.some((group) => group.state === "approved" && group.members.some((member) => member.proposal_id === preview?.id));
  const draft = preview && run?.proposals.find((item) => item.id === preview.id);
  return <details className="agent-core task-drawer" open>
    <summary>Agent Core <span className="subtle"> · {run?.state.replaceAll("_", " ") ?? "idle"}</span></summary>
    <div className="stack drawer-content">
      {error && <p className="error-text" role="alert">{error}</p>}
      {ready && <form className="card stack" onSubmit={(event) => void propose(event)}>
        <label>Development objective<textarea rows={2} required maxLength={3500} value={objective} onChange={(event) => setObjective(event.target.value)}
          placeholder="Describe the changes you want to review…" /></label>
        <div className="field-grid">
          <label>Maximum proposals<input type="number" min={1} max={12} value={limit} onChange={(event) => setLimit(Number(event.target.value))} required /></label>
          {previousRun === null && <label>Planning iterations<input type="number" min={1} max={8} value={iterations} onChange={(event) => setIterations(Number(event.target.value))} required /></label>}
          <label>Planning deadline (seconds)<input type="number" min={10} max={180} value={timeout} onChange={(event) => setTimeoutSeconds(Number(event.target.value))} required /></label>
        </div>
        {previousRun !== null && <p className="subtle">Continuing objective from run #{previousRun}. <button type="button" className="button" onClick={() => setPreviousRun(null)}>Start a separate objective</button></p>}
        <label className="inline-actions"><input type="checkbox" checked={nativeReads} onChange={(event) => setNativeReads(event.target.checked)} /> Use native read tools when supported</label>
        <button className="button accent self-start" disabled={!config.model || planning || busy}>{planning ? "Planning…" : "Analyze workspace and propose plan"}</button>
        {!config.model && <p className="subtle">Select a model in Models.</p>}
      </form>}
      {run && <div className="card stack">
        <strong>{run.objective}</strong>
        <p className="subtle">{run.model} · Iteration {run.iteration}/{run.max_iterations} · {run.state.replaceAll("_", " ")} · {run.proposals.filter((item) => item.state === "applied").length} verified</p>
        {run.checkpoint_id && <p className="subtle">Plan checkpoint #{run.checkpoint_id}</p>}
        {run.error && <p className="error-text">{run.error}</p>}
        <div className="inline-actions wrap-actions">
          <button className={"button " + (run.mode === "plan" ? "accent" : "")} disabled={busy || !canChangeMode} aria-pressed={run.mode === "plan"}
            onClick={() => void perform(() => api.agentMode(run.id, "plan"))}>Plan</button>
          <button className={"button " + (run.mode === "act" ? "accent" : "")} disabled={busy || !canChangeMode} aria-pressed={run.mode === "act"}
            onClick={() => void perform(() => api.agentMode(run.id, "act"))}>Act</button>
          {run.can_write ? <button className="button" disabled={busy} onClick={() => void perform(() => api.agentGrant(workspace,false,false))}>Revoke workspace writes</button>
            : <button className="button" disabled={busy} onClick={() => {
              if (!grantConfirm) {setGrantConfirm(true);return;}
              setGrantConfirm(false); void perform(() => api.agentGrant(workspace,true,true));
            }}>{grantConfirm ? "Confirm individual file approvals" : "Enable individual file approvals"}</button>}
          {(inApproval || activePlanning.includes(run.state)) && <button className="button" disabled={busy} onClick={() => void perform(() => api.agentControl(run.id,"pause"))}>Pause</button>}
          {["paused","interrupted"].includes(run.state) && <button className="button" disabled={busy} onClick={() => void perform(() => api.agentControl(run.id,"resume"))}>Resume for review</button>}
          {!ready && <button className="button danger" disabled={busy} onClick={() => void perform(() => api.agentControl(run.id,"cancel"))}>Cancel task</button>}
          {["paused","completed","failed"].includes(run.state) && <button className="button" disabled={busy || run.iteration >= run.max_iterations} onClick={() => {
            void perform(async () => {
              if (run.state === "paused") await api.agentControl(run.id,"cancel");
              setObjective(run.objective); setPreviousRun(run.id);
            });
          }}>Prepare the next iteration</button>}
        </div>
        {run.plan && <details open><summary>Plan and verification criteria</summary><p>{run.plan.summary}</p>
          <ol>{run.plan.steps.map((step,index) => <li key={index}><strong>{index+1}. {step.title}</strong><p className="subtle">{step.criteria}</p></li>)}</ol>
        </details>}
        {run.proposals.map((item) => <article key={item.id} className="row agent-operation">
          <div><strong>#{item.id} · {item.kind} · {item.path}</strong><p className="subtle">{item.kind === "command" ? "Review inputs and command approval in Terminal" : `${item.state.replaceAll("_", " ")} · Workspace change`}</p></div>
          <button className="button" disabled={busy} onClick={() => void perform(async () => { setPreview(await api.agentPreview(item.id)); setEvidence(""); })}>Review operation</button>
        </article>)}
      </div>}
      {run && <ChangeSets key={`changes-${run.id}`} run={run} busy={busy} canApprove={!!canApprove} perform={perform} />}
      {run && <TaskGraph key={`tasks-${run.id}`} run={run} busy={busy} perform={perform} />}
      {preview && draft && <div className="card stack">
        <div className="toolbar" ref={previewHeading} tabIndex={-1}><strong>Operation #{preview.id} · {preview.path}</strong><button className="button" onClick={() => setPreview(null)}>Close preview</button></div>
        <p>{preview.reason}</p>
        <p className="subtle">{preview.kind === "command" ? "Risk · Isolated process execution · individual approval" : "Risk · Workspace modification · individual approval"}</p>
        {preview.kind === "command" && <><pre className="agent-code">{preview.after}</pre><p className="subtle">Review an exact input snapshot and approval in Terminal.</p></>}
        {preview.kind === "directory" && <p className="subtle">Creates one new directory at the displayed workspace-relative path.</p>}
        {preview.diff && <>
          <button className="button self-start" onClick={() => setSplit(!split)}>{split ? "Unified diff" : "Side-by-side diff"}</button>
          {split ? <div className="agent-split"><pre className="agent-code">{preview.before ?? "(new file)"}</pre><pre className="agent-code">{preview.after}</pre></div>
            : <pre className="agent-code">{preview.diff.split("\n").map((line,index) => <span key={index} className={line.startsWith("+") ? "added" : line.startsWith("-") ? "removed" : ""}>{line}{"\n"}</span>)}</pre>}
        </>}
        <p className="subtle path">Expected SHA-256 before: {preview.before_hash ?? "absent"} · after: {preview.after_hash ?? "—"}</p>
        <div className="inline-actions wrap-actions">
          {draft.state === "pending" && inApproval && !previewReserved && <>
            <button className="button accent" disabled={!canApprove || busy} onClick={() => void perform(() => api.agentDecide(preview.id,preview.digest,"approve"))}>Approve exact change</button>
            <button className="button" disabled={busy} onClick={() => void perform(() => api.agentDecide(preview.id,preview.digest,"request_changes"))}>Request changes</button>
            <button className="button danger" disabled={busy} onClick={() => void perform(() => api.agentDecide(preview.id,preview.digest,"reject"))}>Reject</button>
          </>}
          {draft.state === "approved" && <button className="button accent" disabled={!canApprove || busy} onClick={() => void perform(() => api.agentApply(preview.id,preview.digest))}>Apply approved change</button>}
          {draft.state === "requires_review" && <>
            <button className="button" disabled={busy} onClick={() => void perform(async () => setEvidence(await api.agentInspect(preview.id,false)))}>Inspect current contents</button>
            {evidence === "matches_proposed_contents" && <button className="button accent" disabled={busy}
              onClick={() => void perform(async () => setEvidence(await api.agentInspect(preview.id,true)))}>Confirm observed result</button>}
          </>}
          {draft.state === "applied" && preview.kind === "file" && <>
            {preview.before_hash && <button className="button" disabled={busy} onClick={() => void perform(() => api.agentRevert(preview.id))}>Propose reversal</button>}
            <button className="button" disabled={busy} onClick={() => {
              if (savedConfirm !== preview.id) {setSavedConfirm(preview.id);return;}
              setSavedConfirm(null);void perform(async () => { await api.agentSaveEvidence(preview.id); setEvidence("Evidence saved in project memory."); });
            }}>{savedConfirm === preview.id ? "Confirm save to memory" : "Save verification evidence"}</button>
          </>}
        </div>
        {evidence && <p className="subtle" role="status">{evidence.replaceAll("_"," ")}</p>}
      </div>}
      <details><summary>Workspace tools</summary>
        <div className="inline-actions wrap-actions">
          <select aria-label="Workspace tool" value={tool} onChange={(event) => {setTool(event.target.value);setArgument(event.target.value === "list_directory" ? "." : "");}}>
            <option value="list_directory">List directory</option><option value="read_file">Read file</option>
            <option value="search_files">Find paths</option><option value="search_code">Search code</option>
            <option value="get_file_metadata">File metadata</option><option value="get_git_status">Git status</option><option value="get_git_diff">Git diff</option><option value="retrieve_project_memory">Retrieve memory</option>
          </select>
          {tool !== "get_git_status" && <input aria-label="Relative path or search phrase" value={argument} onChange={(event) => setArgument(event.target.value)} />}
          <button className="button" disabled={busy} onClick={() => void perform(async () => {
            const value = await api.agentRead(session,tool,tool === "get_git_status" ? {} : (tool.startsWith("search") || tool === "retrieve_project_memory") ? {query:argument} : {path:argument});
            setToolOutput(typeof value === "object" && value && "text" in value ? String(value.text) : JSON.stringify(value,null,2));
          })}>Inspect</button>
          <button className="button" disabled={busy} onClick={() => void perform(async () => setToolOutput(JSON.stringify(await api.agentRegistry(),null,2)))}>Tool schemas</button>
        </div>
        {toolOutput && <pre className="agent-code">{toolOutput}</pre>}
      </details>
      <TerminalPanel key={session} proposals={run?.proposals ?? []} session={session} act={run?.mode === "act"} workspace={workspace} />
      {!!historic.length && <details><summary>Previous objectives</summary>{historic.map((item) =>
        <p key={item.id} className="subtle">#{item.id} · {item.state} · {item.objective}</p>)}</details>}
    </div>
  </details>;
}

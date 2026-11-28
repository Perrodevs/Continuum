import { describeProgress } from "./personalityPresentation";
import type { Definition } from "./personalityApi";
import { allocatedPlanTokens } from "./planningView";
import { agentPresence, presence, type PresenceLease } from "./presenceState";
import { useEffect, useRef, useState, type FormEvent } from "react";
import { ChangeSets, TaskGraph, TerminalPanel } from "./ExecutionPanels";
import { ToolComposer, ToolInspector } from "./ToolPanels";
import GoalPanel from "./GoalPanel";
import { VerificationInspector } from "./VerificationInspector";
import { api, type AgentProposal, type AgentRun, type ModelConfig, type SourceRef } from "./api";

const activePlanning = ["analyzing", "planning"];

export default function AgentCore({ session, workspace, config, changed, personality }: {
  session: number; workspace: number; config: ModelConfig; personality?: Definition; changed: () => void;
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
  const previewTrigger = useRef<HTMLButtonElement>(null);
  const [split, setSplit] = useState(false);
  const [grantConfirm, setGrantConfirm] = useState(false);
  const [savedConfirm, setSavedConfirm] = useState<number | null>(null);
  const [iterations, setIterations] = useState(6);
  const [previousRun, setPreviousRun] = useState<number | null>(null);
  const [nativeReads, setNativeReads] = useState(false);
  const [corrections, setCorrections] = useState(1);
  const [sourcePreview, setSourcePreview] = useState<{source:SourceRef;text:string;current:boolean}|null>(null);
  const [tool, setTool] = useState("list_directory");
  const [argument, setArgument] = useState(".");
  const [toolOutput, setToolOutput] = useState("");
  const run = runs[0];
  const historic = runs.slice(1);
  const approval = useRef<PresenceLease | null>(null);
  const waiting = agentPresence(run?.state, run?.proposals) === "awaiting_approval";

  useEffect(() => {
    const activity = presence.begin("approval", session);
    approval.current = activity;
    return () => { activity.clear(); };
  }, [session]);

  useEffect(() => {
    approval.current?.update(waiting ? "awaiting_approval" : "idle");
  }, [session, waiting]);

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

  function reviewAction(work: () => Promise<unknown>) {
    previewHeading.current?.focus();
    void perform(work);
  }

  async function propose(e: FormEvent) {
    e.preventDefault();
    setPlanning(true);
    setError("");
    setPreview(null);
    try {
      await api.agentPlan(session, { text: objective, max_operations: limit, timeout_seconds: timeout, native_reads: nativeReads, corrections, previous_run: previousRun, max_iterations: iterations }, config);
      setPreviousRun(null);
      changed();
    } catch (reason) { setError(String(reason)); }
    finally {
      setPlanning(false);
      try { setRuns(await api.agentRuns(session)); }
      catch (reason) { setError(String(reason)); }
    }
  }

  const ready = !run || ["completed", "failed", "cancelled"].includes(run.state) || (run.planning_recoverable && previousRun === run.id);
  const inApproval = run?.state === "awaiting_approval";
  const canChangeMode = inApproval || run?.state === "paused" || run?.state === "completed";
  const canApprove = inApproval && run?.mode === "act" && run.can_write;
  const previewReserved = run?.change_sets.some((group) => group.state === "approved" && group.members.some((member) => member.proposal_id === preview?.id));
  const draft = preview && run?.proposals.find((item) => item.id === preview.id);
  return <>
  <details className="agent-core task-drawer" open>
    <summary>Agent Core <span className="subtle"> · {run?.state.replaceAll("_", " ") ?? "idle"}</span></summary>
    <div className="stack drawer-content">
      <p className="subtle">Use this drawer for plans, workspace inspection, and approvals. The Tool Inspector below reviews individual calls in this session.</p>
      {error && <p className="error-text" role="alert">{error}</p>}
      {ready && <form className="card stack" onSubmit={(event) => void propose(event)}>
        <div className="stack"><span>Development objective</span><ToolComposer session={session} label="Development objective" maxLength={3500} value={objective} onChange={setObjective}
          placeholder="Describe the changes you want to review…" /></div>
        <div className="field-grid">
          <label>Maximum proposals<input type="number" min={1} max={12} value={limit} onChange={(event) => setLimit(Number(event.target.value))} required /></label>
          {previousRun === null && <label>Planning iterations<input type="number" min={1} max={8} value={iterations} onChange={(event) => setIterations(Number(event.target.value))} required /></label>}
          <label>Automatic corrections<input type="number" min={0} max={2} value={corrections} onChange={(event) => setCorrections(Number(event.target.value))} required /></label>
          <label>Planning deadline (seconds)<input type="number" min={10} max={180} value={timeout} onChange={(event) => setTimeoutSeconds(Number(event.target.value))} required /></label>
        </div>
        {previousRun !== null && <p className="subtle">Continuing objective from run #{previousRun}. <button type="button" className="button" onClick={() => setPreviousRun(null)}>Start a separate objective</button></p>}
        <label className="inline-actions"><input type="checkbox" checked={nativeReads} onChange={(event) => setNativeReads(event.target.checked)} /> Use native read tools when supported</label>
        <button className="button accent self-start" disabled={!config.model || planning || busy}>{planning ? "Planning…" : "Analyze workspace and propose plan"}</button>
        {!config.model && <p className="subtle">Select a model in Models.</p>}
      </form>}
      {run && <div className="card stack">
        <strong>{run.objective}</strong>
        <p className="subtle">{run.model} · Iteration {run.iteration}/{run.max_iterations} · {describeProgress(run.state, "Plan", personality)} · {run.proposals.filter((item) => item.state === "applied").length} applied</p>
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
          {["paused","interrupted"].includes(run.state) && !run.planning_recoverable && <button className="button" disabled={busy} onClick={() => void perform(() => api.agentControl(run.id,"resume"))}>Resume for review</button>}
          {!ready && <button className="button danger" disabled={busy} onClick={() => void perform(() => api.agentControl(run.id,"cancel"))}>Cancel task</button>}
          {["paused","completed","failed"].includes(run.state) && !run.planning_recoverable && <button className="button" disabled={busy || run.iteration >= run.max_iterations} onClick={() => {
            void perform(async () => {
              if (run.state === "paused") await api.agentControl(run.id,"cancel");
              setObjective(run.objective); setPreviousRun(run.id);
            });
          }}>{run.verification?.status === "correction_required" ? "Prepare verification correction" : "Prepare the next iteration"}</button>}
        </div>
        {run.planning_recoverable && <button className="button self-start" disabled={busy || planning} onClick={() => {
          setObjective(run.objective); setPreviousRun(run.id);
          setNativeReads(run.attempts.at(-1)?.details.native_reads ?? false);
        }}>Prepare plan recovery</button>}
        <PlanningAttempts run={run} read={source => void perform(async () => {
          const value = await api.agentRead(session, "read_source_range", {path:source.path, start_line:source.start_line, count:source.end_line-source.start_line+1}) as SourceRef & {text:string};
          setSourcePreview({ source, text:value.text, current:value.sha256 === source.sha256 });
        })} />
        {sourcePreview && <section className="card stack" aria-label="Source excerpt">
          <div className="toolbar"><strong>{sourcePreview.source.path} · lines {sourcePreview.source.start_line}–{sourcePreview.source.end_line}</strong><button className="button" onClick={() => setSourcePreview(null)}>Close excerpt</button></div>
          <p className="subtle">{sourcePreview.current ? "Matches the source fingerprint used for planning." : "The source changed after planning. Showing current workspace text."}</p>
          <pre className="agent-code">{sourcePreview.text}</pre>
        </section>}
        {run.plan && <details open><summary>Plan and verification criteria</summary><p>{run.plan.summary}</p>
          <ol>{run.plan.steps.map((step,index) => <li key={index}><strong>{index+1}. {step.title}</strong><p className="subtle">{step.criteria}</p></li>)}</ol>
        </details>}
        {run.proposals.map((item) => <article key={item.id} className="row agent-operation">
          <div><strong>#{item.id} · {item.kind} · {item.path}</strong><p className="subtle">{item.kind === "command" ? "Review inputs and command approval in Terminal" : `${item.state.replaceAll("_", " ")} · Workspace change`}</p></div>
          <button className="button" disabled={busy} onClick={(event) => {
            previewTrigger.current = event.currentTarget;
            void perform(async () => { setPreview(await api.agentPreview(item.id)); setEvidence(""); });
          }}>Review operation</button>
        </article>)}
      </div>}
      {run && <ChangeSets key={`changes-${run.id}`} run={run} busy={busy} canApprove={!!canApprove} perform={perform} />}
      {run?.verification && <VerificationInspector key={`verification-${run.id}`} run={run} busy={busy} perform={perform} />}
      {run && <TaskGraph key={`tasks-${run.id}`} run={run} busy={busy} perform={perform} />}
      {preview && draft && <section className="card stack" aria-label={`Review operation ${preview.id}`}>
        <div className="toolbar" ref={previewHeading} tabIndex={-1}>
          <strong>Operation #{preview.id} · {preview.path}</strong><button className="button" onClick={() => {
            setPreview(null); previewTrigger.current?.focus();
          }}>Close preview</button>
        </div>
        <p className="subtle" role="status">Operation status · {draft.state.replaceAll("_", " ")}</p>
        <p>{preview.reason}</p>
        <p className="subtle">{preview.kind === "command" ? "Risk · Isolated process execution · individual approval" : "Risk · Workspace modification · individual approval"}</p>
        {preview.kind === "command" && <><pre className="agent-code">{preview.after}</pre><p className="subtle">Review an exact input snapshot and approval in Terminal.</p></>}
        {preview.kind === "directory" && <p className="subtle">Creates one new directory at the displayed workspace-relative path.</p>}
        {run?.plan?.precision_edits?.filter(edit=>edit.path===preview.path).map(edit=><details key={edit.path}><summary>Precision Editing Inspector · v{edit.version}</summary>
          <p className="subtle path">Validated source · {edit.expected}</p>
          {edit.edits.map((instruction,index)=><pre className="agent-code" key={index}>{JSON.stringify(instruction,null,2)}</pre>)}
          <p className="subtle">Proposal {draft.state} · Last observed hash {draft.observed_hash ?? "Awaiting inspection"}</p>
        </details>)}
        {preview.diff && <>
          <button className="button self-start" onClick={() => setSplit(!split)}>{split ? "Unified diff" : "Side-by-side diff"}</button>
          {split ? <div className="agent-split"><pre className="agent-code">{preview.before ?? "(new file)"}</pre><pre className="agent-code">{preview.after}</pre></div>
            : <pre className="agent-code">{preview.diff.split("\n").map((line,index) => <span key={index} className={line.startsWith("+") ? "added" : line.startsWith("-") ? "removed" : ""}>{line}{"\n"}</span>)}</pre>}
        </>}
        <p className="subtle path">Expected SHA-256 before: {preview.before_hash ?? "absent"} · after: {preview.after_hash ?? "—"}</p>
        <div className="inline-actions wrap-actions">
          {draft.state === "pending" && inApproval && !previewReserved && <>
            <button className="button accent" disabled={!canApprove || busy} onClick={() => reviewAction(() => api.agentDecide(preview.id,preview.digest,"approve"))}>Approve exact change</button>
            <button className="button" disabled={busy} onClick={() => reviewAction(() => api.agentDecide(preview.id,preview.digest,"request_changes"))}>Request changes</button>
            <button className="button danger" disabled={busy} onClick={() => reviewAction(() => api.agentDecide(preview.id,preview.digest,"reject"))}>Reject</button>
          </>}
          {draft.state === "approved" && <button className="button accent" disabled={!canApprove || busy} onClick={() => reviewAction(() => api.agentApply(preview.id,preview.digest))}>Apply approved change</button>}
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
      </section>}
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
      <TerminalPanel key={`terminal-${session}`} proposals={run?.proposals ?? []} session={session} act={run?.mode === "act"} workspace={workspace} />
      {!!historic.length && <details><summary>Previous objectives</summary>{historic.map((item) =>
        <div key={item.id}><p className="subtle">#{item.id} · {item.state} · {item.objective}</p><PlanningAttempts run={item} /></div>)}</details>}
    </div>
  </details>
  <GoalPanel session={session} config={config} agentRuns={runs} personality={personality} />
  <ToolInspector session={session} revision={run?.id ?? 0} objective={run?.objective} />
  </>;
}

function PlanningAttempts({run, read}: {run:AgentRun; read?:(source:SourceRef)=>void}) {
  if (!run.attempts.length) return null;
  return <details>
    <summary>Planning attempts ({run.attempts.length})</summary>
    <details><summary>Adaptive correction · {run.state}</summary><p className="subtle">Planning {run.retry_usage.planning}/{run.retry_usage.limits.planning} · Schema repairs {run.retry_usage.schema}/{run.retry_usage.limits.schema} · Preflight {run.retry_usage.preflight}/{run.retry_usage.limits.substantive-1} · Diagnostic {run.retry_usage.diagnostic} · Substantive {run.retry_usage.preflight+run.retry_usage.diagnostic}/{run.retry_usage.limits.substantive} · Model requests {run.retry_usage.requests}/{run.retry_usage.limits.requests}</p><p className="subtle">The last substantive correction is reserved for failed verification.</p></details>
    {run.attempts.map(({number, request_id, stage, duration_ms, error, details}) => {
      const budget = details.budget;
      return <details className="card" key={request_id}>
        <summary>Attempt {number} · {stage.replaceAll("_", " ")}{duration_ms === null ? "" : ` · ${duration_ms.toLocaleString()} ms`}</summary>
        <p className="subtle">{run.provider} · {run.model} · {details.provider_requests} model requests</p>
        <p className="subtle">Local request ID {request_id}</p>
        {error && <p className="error-text">{error}</p>}
        {details.requirements && (details.requirements.files.length > 0 || details.requirements.commands.length > 0) && <div className="stack">
          <strong>Explicit requirements</strong>
          <ul>
            {details.requirements.files.map(path => <li key={path}>Create <code>{path}</code></li>)}
            {details.requirements.commands.map(command => <li key={JSON.stringify(command)}>Offline command <code>{JSON.stringify([command.executable, ...command.args])}</code> · approval required</li>)}
          </ul>
        </div>}
        {details.compaction_id && <p className="subtle">Context compacted · snapshot #{details.compaction_id} · history {details.history_before?.toLocaleString()} → {details.history_used?.toLocaleString()} estimated tokens</p>}
        {details.compaction_deferred && <p className="subtle">Compaction deferred or could not be saved. Original history remains available.</p>}
        {details.outline && stage !== "accepted" && <p className="subtle">Validated outline saved for recovery.</p>}
        {budget && <div className="stack" aria-label="Agent plan context budget">
          <strong>Agent Plan context</strong>
          <span>{budget.estimated_input.toLocaleString()} estimated input / {budget.window.toLocaleString()} effective tokens · {details.configured_window.toLocaleString()} configured</span>
          <progress max={budget.window} value={allocatedPlanTokens(budget)} aria-label="Allocated Agent Plan context" />
          <span>Output reserve {budget.output_reserved.toLocaleString()} · Safety margin {budget.safety_margin.toLocaleString()}</span>
          <span>Count method {budget.count_kind.replaceAll("_", " ")}</span>
          {details.dependencies?.map(d=><span key={d.path}>Offline declarations · {d.path} · {d.modules.join(", ")} · {d.estimated_tokens} estimated tokens · {d.sha256}</span>)}
          {details.termination && <span>Provider finish reason · {details.termination}</span>}
          <span>Provider usage {details.input_reported ?? "unavailable"} in · {details.output_reported ?? "unavailable"} out · reasoning {details.reasoning_reported ?? "unreported"}</span>
          <dl>{Object.entries(budget.categories).map(([category, count]) => <div key={category}><dt>{category.replaceAll("_", " ")}</dt><dd>{count.toLocaleString()}</dd></div>)}</dl>
        </div>}
        {!!details.sources.length && <div className="stack"><strong>Retrieved source</strong>{details.sources.map(source =>
          <div key={`${source.path}:${source.start_line}:${source.end_line}`} className="inline-actions wrap-actions">
            <span>{source.path}:{source.start_line}–{source.end_line}</span>
            {read && <button className="button" onClick={() => read(source)}>Read excerpt</button>}
          </div>)}</div>}
        {!!(details.reused_sources || details.stale_sources) && <p className="subtle">{details.reused_sources} verified references reused · {details.stale_sources} stale references detected</p>}
        {details.inspection_budget && <p className="subtle">Native inspection input {details.inspection_budget.estimated_input.toLocaleString()} estimated · tool schema {details.inspection_budget.categories.tool_definitions?.toLocaleString() ?? "unavailable"}</p>}
        {!!details.tool_results.length && <ul>{details.tool_results.map((result,index) =>
          <li key={index}>{result.tool} · {result.bytes} bytes · {result.included ? "included" : "omitted"}</li>)}</ul>}
      </details>;
    })}
  </details>;
}

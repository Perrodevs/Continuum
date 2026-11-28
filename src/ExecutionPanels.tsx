import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState, type FormEvent } from "react";
import { canCancelCommand, mayApproveCommand, mayReviewReport, profileLabel, terminalLabel } from "./runtimeView";
import { api, type AgentProposal, type AgentRun, type CommandInputs, type ExecutionBackends, type GroupObservation, type SandboxLimits, type SandboxStatus, type RuntimeStatus, type RuntimePreview, type RuntimeRecord, type SandboxSnapshot } from "./api";

type ActionProps = {run: AgentRun; busy: boolean; perform: (work: () => Promise<unknown>) => Promise<void>};

export function ChangeSets({run, busy, perform, canApprove}: ActionProps & {canApprove: boolean}) {
  const [selected, setSelected] = useState<number[]>([]);
  const [reviewed, setReviewed] = useState<Record<number, string>>({});
  const [diff, setDiff] = useState<AgentProposal>();
  const [observations, setObservations] = useState<Record<number, GroupObservation[]>>({});
  const pending = run.proposals.filter((proposal) => proposal.kind === "file" && proposal.state === "pending" &&
    !run.change_sets.some((set) => set.state === "approved" && set.members.some((member) => member.proposal_id === proposal.id)));
  const group = pending.filter((proposal) => selected.includes(proposal.id));
  if (pending.length < 2 && !run.change_sets.length) return null;

  return <details className="card stack"><summary>Coordinated changes</summary>
    {pending.length >= 2 && <>
      <p className="subtle">Select and review each file. Any selected file that changed since review blocks the set before publication.</p>
      {pending.map((proposal) => <div className="inline-actions wrap-actions" key={proposal.id}>
        <label><input type="checkbox" checked={selected.includes(proposal.id)} onChange={(event) => {
          const checked = event.target.checked;
          setSelected((current) => checked ? [...current, proposal.id] : current.filter((id) => id !== proposal.id));
        }} /> {proposal.path}</label>
        <button className="button" disabled={busy} onClick={() => void perform(async () => {
          const preview = await api.agentPreview(proposal.id);
          setDiff(preview);
          setReviewed((state) => ({...state, [proposal.id]: preview.digest}));
        })}>{reviewed[proposal.id] === proposal.digest ? "View diff again" : "Review diff"}</button>
      </div>)}
      {diff?.diff && <div><strong>{diff.path}</strong><pre className="agent-code">{diff.diff}</pre></div>}
      <button className="button accent" disabled={busy || !canApprove || group.length < 2 || group.some((file) => reviewed[file.id] !== file.digest)}
        onClick={() => void perform(async () => {
          await api.agentGroupApprove(run.id, group.map((file) => [file.id, file.digest]));
          setSelected([]); setDiff(undefined);
        })}>Approve exact set ({group.length} files)</button>
    </>}
    {run.change_sets.map((set) => <div key={set.id} className="stack records">
      <strong>Change set #{set.id} · {set.state.replaceAll("_", " ")}</strong>
      <ul>{set.members.map((member) => <li key={member.proposal_id}>
        {run.proposals.find((p) => p.id === member.proposal_id)?.path ?? member.proposal_id} · {member.phase}
      </li>)}</ul>
      {set.state === "approved" && <button className="button accent self-start" disabled={busy || !canApprove}
        onClick={() => void perform(() => api.agentGroupApply(set.id, set.digest))}>Apply approved set</button>}
      {set.state === "requires_review" && <>
        <button className="button self-start" disabled={busy} onClick={() => void perform(async () => {
          const found = await api.agentGroupInspect(set.id, false);
          setObservations((current) => ({...current, [set.id]: found}));
        })}>Inspect current files</button>
        {observations[set.id] && <>
          <ul>{observations[set.id].map((file) => <li key={file.proposal_id}>
            {file.path} · {file.observed.replaceAll("_", " ")}
            {file.can_reverse && " · reversible after review"}
            {file.stage_hint && <div className="subtle">Possible staging file {file.stage_hint}</div>}
          </li>)}</ul>
          <button className="button self-start" disabled={busy} onClick={() => void perform(async () => {
            const found = await api.agentGroupInspect(set.id, true);
            setObservations((current) => ({...current, [set.id]: found}));
          })}>Close review and discard unapplied approvals</button>
        </>}
      </>}
    </div>)}
  </details>;
}

export function TaskGraph({run, busy, perform}: ActionProps) {
  const [title, setTitle] = useState("");
  const [criterion, setCriterion] = useState("");
  const [priority, setPriority] = useState(3);
  const [parent, setParent] = useState("");
  const [proposal, setProposal] = useState("");
  const [dependencies, setDependencies] = useState<number[]>([]);
  const canEdit = ["awaiting_approval", "paused", "completed"].includes(run.state);
  const name = (id: number) => run.tasks.find((task) => task.id === id)?.title ?? String(id);

  function add(event: FormEvent) {
    event.preventDefault();
    void perform(async () => {
      await api.agentTaskCreate(run.id, {title, criterion, priority, parent_id: parent ? Number(parent) : null, proposal_id: proposal ? Number(proposal) : null, dependencies});
      setTitle(""); setCriterion(""); setProposal(""); setParent(""); setDependencies([]);
    });
  }

  return <details className="card stack"><summary>Task dependencies ({run.tasks.length})</summary>
    {run.tasks.map((task) => <article key={task.id} className="records">
      <strong>{task.title} · {(task.state === "completed" && task.verification_status && !["fully_verified", "not_applicable"].includes(task.verification_status) ? "linked evidence recorded" : task.state.replaceAll("_", " "))}</strong>
      <p className="subtle">{task.criterion} · Priority {task.priority}{task.parent_id ? ` · Parent ${name(task.parent_id)}` : ""}</p>
      {task.dependencies.length > 0 && <p className="subtle">Depends on {task.dependencies.map(name).join(", ")}</p>}
      {task.blockers.length > 0 && <p className="subtle">Waiting for {task.blockers.map(name).join(", ")}</p>}
      {task.state === "pending_verification" && <button className="button" disabled={busy || !canEdit}
        onClick={() => void perform(() => api.agentTaskVerify(task.id))}>Verify task evidence</button>}
    </article>)}
    {canEdit && <form onSubmit={add} className="stack records">
      <div className="field-grid">
        <label>Task<input required maxLength={250} value={title} onChange={(event) => setTitle(event.target.value)} /></label>
        <label>Completion criterion<input required maxLength={800} value={criterion} onChange={(event) => setCriterion(event.target.value)} /></label>
        <label>Priority (1–5)<input required type="number" min={1} max={5} value={priority} onChange={(event) => setPriority(Number(event.target.value))} /></label>
        <label>Parent task<select value={parent} onChange={(event) => setParent(event.target.value)}>
          <option value="">None</option>{run.tasks.filter((task) => task.state !== "completed").map((task) => <option key={task.id} value={task.id}>{task.title}</option>)}
        </select></label>
        <label>Proposal evidence<select value={proposal} onChange={(event) => setProposal(event.target.value)}>
          <option value="">Use subtask evidence</option>
          {run.proposals.filter((item) => ((item.kind === "file" && ["pending", "applied"].includes(item.state)) || item.kind === "command") && !run.tasks.some((task) => task.proposal_id === item.id))
            .map((item) => <option key={item.id} value={item.id}>{item.kind === "command" ? item.reason : item.path}</option>)}
        </select></label>
      </div>
      {!!run.tasks.length && <fieldset><legend>Required tasks</legend>{run.tasks.map((task) => <label className="inline-actions" key={task.id}>
        <input type="checkbox" checked={dependencies.includes(task.id)} onChange={(event) => {
          const checked = event.target.checked;
          setDependencies((current) => checked ? [...current, task.id] : current.filter((id) => id !== task.id));
        }} />{task.title}
      </label>)}</fieldset>}
      <button className="button self-start" disabled={busy}>Add task</button>
    </form>}
  </details>;
}

function useBackends() {
  const [result, setResult] = useState<ExecutionBackends>();
  const [error, setError] = useState("");
  useEffect(() => {
    let active = true;
    void api.executionBackends().then((report) => { if (active) setResult(report); })
      .catch((reason) => { if (active) setError(String(reason)); });
    return () => { active = false; };
  }, []);
  return {result, error};
}

const sandboxFields = [
  {field:"memory_mib", title:"Memory (MiB)", min:512, max:4096},
  {field:"cpus", title:"Virtual CPUs", min:1, max:4},
  {field:"disk_mib", title:"Disk budget (MiB)", min:256, max:8192},
  {field:"timeout_seconds", title:"Command timeout (s)", min:5, max:180},
  {field:"output_kib", title:"Output limit (KiB)", min:4, max:256},
] as const;

export function BackendDiagnostics() {
  const {result, error} = useBackends();
  const [status, setStatus] = useState<SandboxStatus>();
  const [runtime, setRuntime] = useState<RuntimeStatus>();
  const [limits, setLimits] = useState<SandboxLimits>();
  const [notice, setNotice] = useState("");
  const [failure, setFailure] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let active = true;
    void Promise.all([api.sandboxStatus(), api.runtimeStatus()]).then(([next, runtime]) => {
      if (active) {setStatus(next); setLimits(next.limits); setRuntime(runtime);}
    }).catch((reason) => {if (active) setFailure(String(reason));});
    return () => {active = false;};
  }, []);

  async function update(action?: () => Promise<unknown>, message = "") {
    setBusy(true); setFailure(""); setNotice("");
    try {
      await action?.();
      const [next, runtime] = await Promise.all([api.sandboxStatus(), api.runtimeStatus()]);
      setStatus(next); setLimits(next.limits); setRuntime(runtime); setNotice(message);
    } catch (reason) {
      setFailure(String(reason));
    } finally {
      setBusy(false);
    }
  }

  return <details className="card stack records" open><summary>Sandbox Manager</summary>
    {(error || failure) && <p className="error-text" role="alert">{error || failure}</p>}
    {notice && <p role="status">{notice}</p>}
    {status && <div className="stack">
      <strong>{status.backend ?? "No selected backend"} · {runtime?.active ? "Operation active" : runtime?.available ? "Boot image verified" : status.lifecycle.replaceAll("_"," ")}</strong>
      {runtime && <>
        <p>{runtime.guest} · {runtime.available ? "Pinned artifacts verified" : "Setup required"} · Network {runtime.network}</p>
        <p className="subtle">{runtime.detail} One guest at a time. Guest scratch limit 8 MiB.</p>
        {runtime.active && <p className="subtle">Active operation {runtime.active}</p>}
        <details><summary>Runtime Profiles</summary>
          {runtime.profiles.map((profile) => <details key={profile.id}>
            <summary>{profile.language} {profile.version} · {profileLabel(profile.enabled, profile.available)}</summary>
            <p className="subtle">{profile.dependency} · {profile.min_memory_mib} MiB minimum
              {profile.available && ` · ${(profile.storage_bytes / 1024 ** 2).toFixed(1)} MiB including shared inputs`}</p>
            <div className="inline-actions wrap-actions">
              <button className="button" disabled={busy} onClick={()=>void update(()=>api.runtimeSetProfile(profile.id,!profile.enabled))}>{profile.enabled ? "Disable profile" : "Enable profile"}</button>
              <button className="button" disabled={busy} onClick={()=>void update()}>Verify artifact integrity</button>
            </div>
            <ul>{profile.operations.map((operation) => <li key={operation}>{operation}</li>)}</ul>
            {profile.last_success && <p className="subtle">Last successful execution {profile.last_success} UTC</p>}
          </details>)}
          <p className="subtle">Rust toolchains are unavailable.</p>
        </details>
      </>}
      {status.snapshot ? <div className="inline-actions wrap-actions">
        <p>Prepared input copy · proposal #{status.snapshot.command_proposal} · {status.snapshot.file_count} files · {status.snapshot.total_bytes} bytes</p>
        <button className="button" disabled={busy} onClick={() => {
          const id = status.snapshot?.id;
          if (id) void update(() => api.sandboxDiscard(id), "Input copy discarded.");
        }}>Discard input copy</button>
      </div> : <p className="subtle">No input copy prepared.</p>}
    </div>}
    {limits && <form className="stack records" onSubmit={(event) => {
      event.preventDefault();
      void update(() => api.sandboxLimits(limits), "Sandbox limits saved.");
    }}>
      <div className="field-grid">{sandboxFields.map(({field,title,min,max}) => <label key={field}>{title}
        <input type="number" required min={min} max={max} value={limits[field]} disabled={busy}
          onChange={(event) => setLimits({...limits,[field]:Number(event.target.value)})} />
      </label>)}</div>
      <p className="subtle">Changing any limit discards the prepared input copy.</p>
      <div className="inline-actions wrap-actions">
        <button className="button" disabled={busy}>Save limits</button>
        <button className="button" type="button" disabled={busy} onClick={() => void update()}>Refresh status</button>
      </div>
    </form>}
    {result && <details><summary>Detected backends</summary>
      <p className="subtle">{result.host_platform} · {result.architecture} · {result.reason}</p>
      <ul>{result.candidates.map((item) => <li key={item.name}><strong>{item.name} · {item.availability}</strong><p className="subtle">{item.note}</p></li>)}</ul>
    </details>}
  </details>;
}

function CommandInputReview({command, act, onChange}: {command: AgentProposal; act:boolean; onChange: () => Promise<void>}) {
  const [snapshot, setSnapshot] = useState<SandboxSnapshot>();
  const [preview, setPreview] = useState<RuntimePreview>();
  const commandHeading = useRef<HTMLDivElement>(null);
  const [approval, setApproval] = useState<string>();
  const [minimum, setMinimum] = useState("");
  const [running, setRunning] = useState(false);
  const [selection, setSelection] = useState("");
  const [manifest, setManifest] = useState<CommandInputs>();
  const [changed, setChanged] = useState(false);
  const [snapshotNotice, setSnapshotNotice] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const paths = selection.split("\n").map((path) => path.trim()).filter(Boolean);
  const [usedCopy, setUsedCopy] = useState(false);

  useEffect(() => {
    if (preview) commandHeading.current?.focus();
  }, [preview, approval]);

  async function inspect(event: FormEvent) {
    event.preventDefault();
    setBusy(true);
    setError("");
    try {
      const next = await api.agentCommandInputs(command.id, command.digest, paths);
      setChanged(manifest !== undefined && next.fingerprint !== manifest.fingerprint);
      setManifest(next);
    } catch (reason) {
      setError(String(reason));
      setManifest(undefined);
      setChanged(false);
    } finally {
      setBusy(false);
    }
  }

  async function prepareSnapshot(reviewed: CommandInputs) {
    setBusy(true); setError(""); setSnapshotNotice("");
    try {
      const prepared = await api.sandboxPrepare({proposal:command.id, proposal_digest:command.digest,
        reviewed_fingerprint:reviewed.fingerprint, paths});
      setSnapshot(prepared); setPreview(undefined); setApproval(undefined); setUsedCopy(false);
      setSnapshotNotice(`Prepared ${prepared.file_count} files in memory.`);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  async function decision(work: () => Promise<void>) {
    setBusy(true); setError("");
    try { await work(); await onChange(); }
    catch (reason) { setError(String(reason)); }
    finally { setBusy(false); }
  }

  async function execute(id:string) {
    setRunning(true); setError(""); setApproval(undefined); setPreview(undefined); setUsedCopy(true);
    try { await api.runtimeStart(id); }
    catch (reason) { setError(String(reason)); }
    finally { setRunning(false); await onChange(); }
  }

  return <form className="stack records" onSubmit={(event) => void inspect(event)}>
    <label>Input files, one workspace-relative path per line
      <textarea rows={3} value={selection} disabled={busy} maxLength={22_000} onChange={(event) => {
        setSelection(event.target.value); setManifest(undefined); setChanged(false); setError("");
      }} />
    </label>
    <button className="button self-start" disabled={busy || !paths.length || paths.length > 64}>
      {manifest ? "Recheck selected files" : "Inspect selected files"}
    </button>
    <p className="subtle">Command execution requires Act mode, a reviewed copy and an individual approval.</p>
    {error && <p className="error-text" role="alert">{error}</p>}
    {changed && <p className="error-text" role="status">Inputs changed since the last review.</p>}
    {snapshotNotice && <p role="status">{snapshotNotice}</p>}
    {manifest && <div className="stack">
      <p className="subtle">{manifest.files.length} files · {manifest.total_bytes} bytes</p>
      <pre className="agent-code">SHA-256 {manifest.fingerprint}</pre>
      <button type="button" className="button self-start" disabled={busy || !!snapshot || running} onClick={() => void prepareSnapshot(manifest)}>Prepare disposable input copy</button>
      <ul>{manifest.files.map((file) => <li key={file.path}>
        <strong>{file.path}</strong><div className="subtle path">{file.bytes} bytes · {file.sha256}</div>
      </li>)}</ul>
    </div>}
    {snapshot && <div className="stack">
      <label>Minimum passing tests for test commands
        <input type="number" placeholder="1" min={1} max={10000} value={minimum} disabled={!!approval || running || busy} onChange={(e) => {
          setMinimum(e.target.value); setPreview(undefined);
        }} />
      </label>
      <div className="inline-actions wrap-actions">
        <button type="button" className="button" disabled={!mayApproveCommand(act,busy,running) || !!approval || usedCopy}
          onClick={() => void decision(async () => setPreview(await api.runtimePreview(snapshot.id,minimum ? Number(minimum) : null)))}>Review command approval</button>
        <button type="button" className="button" disabled={busy || running} onClick={() => void decision(async () => {
          if (approval) await api.runtimeCancel(approval);
          await api.sandboxDiscard(snapshot.id);
          setSnapshot(undefined); setPreview(undefined); setApproval(undefined); setSnapshotNotice(""); setUsedCopy(false);
        })}>Discard input copy</button>
      </div>
      {usedCopy && <p role="status">Starting another command requires a new input copy and approval.</p>}
      {preview && <section className="stack records" aria-label="Exact command approval">
        <div ref={commandHeading} tabIndex={-1}><strong>{preview.purpose}</strong></div>
        <pre className="agent-code">{JSON.stringify([preview.command.executable, ...preview.command.args])}</pre>
        <p>Directory /workspace · {preview.profile} · Network {preview.network} · {preview.backend}</p>
        <p className="subtle">{preview.limits.cpus} vCPU · {preview.limits.memory_mib} MiB RAM · {preview.limits.timeout_seconds}s timeout · {preview.limits.output_kib} KiB output · 8 MiB guest scratch</p>
        {preview.expected_tests !== null && <p>Minimum passing tests {preview.expected_tests}</p>}
        <p className="path subtle">Snapshot {preview.snapshot} · SHA-256 {preview.fingerprint}</p>
        {approval ? <>
          <p role="status">Approved for one run, valid for up to two minutes.</p>
          <div className="inline-actions"><button type="button" className="button accent" disabled={!mayApproveCommand(act,busy,running)}
            onClick={() => void execute(approval)}>Start approved command</button>
          <button type="button" className="button" disabled={busy} onClick={() => void decision(async () => {
            await api.runtimeCancel(approval); setApproval(undefined); setPreview(undefined); setUsedCopy(true);
          })}>Cancel approval</button></div>
        </> : <button type="button" className="button accent self-start" disabled={!mayApproveCommand(act,busy,running)}
          onClick={() => void decision(async () => setApproval(await api.runtimeApprove(preview.snapshot,preview.binding,preview.expected_tests)))}>Approve this command once</button>}
      </section>}
    </div>}
  </form>;
}

function ArtifactReview({id}: {id:string}) {
  const [format,setFormat]=useState("json");
  const [review,setReview]=useState<Awaited<ReturnType<typeof api.runtimeArtifactReview>>>();
  const [note,setNote]=useState("");
  const [busy,setBusy]=useState(false);
  async function action(publish:boolean) {
    setBusy(true);setNote("");
    try {
      if (publish && review) {
        const path=await api.runtimeArtifactPublish(id,format,review.binding);
        setReview(undefined);setNote(`Published ${path}`);
      } else setReview(await api.runtimeArtifactReview(id,format));
    } catch (reason) {setNote(String(reason));}
    finally {setBusy(false);}
  }
  return <details className="records"><summary>Review execution report</summary>
    <select aria-label="Report format" value={format} disabled={busy} onChange={(event)=>{setFormat(event.target.value);setReview(undefined);setNote("");}}>
      <option value="json">JSON</option><option value="md">Markdown</option><option value="txt">Plain text</option>
    </select>
    <button className="button" disabled={busy} onClick={()=>void action(false)}>Preview report</button>
    {review && <div className="stack">
      <p className="path">{review.path} · SHA-256 {review.hash}</p>
      <pre className="agent-code">{review.diff}</pre>
      <button className="button accent self-start" disabled={busy} onClick={()=>void action(true)}>Approve and create report</button>
    </div>}
    {note && <p role="status">{note}</p>}
  </details>;
}

export function TerminalPanel({proposals, session, act, workspace}: {proposals: AgentProposal[]; session:number; act:boolean; workspace?:number}) {
  const [status, setStatus] = useState<RuntimeStatus>();
  const [records, setRecords] = useState<RuntimeRecord[]>([]);
  const [saved, setSaved] = useState<string[]>([]);
  const [recommendations, setRecommendations] = useState<Awaited<ReturnType<typeof api.runtimeRecommend>>>([]);
  const [error, setError] = useState("");
  const commands = proposals.filter((proposal) => proposal.kind === "command");

  const [statusFailed, setStatusFailed] = useState(false);
  const [expanded, setExpanded] = useState(false);
  const [visible, setVisible] = useState(() => !document.hidden);
  const streaming = expanded && visible && records.some((record) => canCancelCommand(record.state));
  const requestId = useRef(0);
  const refresh = useCallback(async () => {
    const request = ++requestId.current;
    try {
      const latest = await api.runtimeHistory(session);
      if (request === requestId.current) setRecords(latest);
    } catch (reason) {
      if (request === requestId.current) setError(String(reason));
    }
  }, [session]);

  useEffect(() => {
    let current = true;
    function visibilityChanged() {
      setVisible(!document.hidden);
      if (!document.hidden) void refresh();
    }
    document.addEventListener("visibilitychange", visibilityChanged);
    window.addEventListener("focus", visibilityChanged);
    const subscription = listen<{source: string; session: number}>("continuum-presence", ({payload}) => {
      if (current && payload?.source === "runtime" && payload.session === session) void refresh();
    });
    // Refresh after subscribing so a command that starts while mounting is visible too.
    void subscription.catch(() => {}).then(() => { if (current) void refresh(); });
    void api.runtimeStatus().then((next) => {if (current) setStatus(next);})
      .catch((reason) => {if (current) {setStatusFailed(true); setError(String(reason));}});
    return () => {
      current = false;
      ++requestId.current;
      document.removeEventListener("visibilitychange", visibilityChanged);
      window.removeEventListener("focus", visibilityChanged);
      void subscription.then((unlisten) => unlisten(), () => {});
    };
  }, [refresh, session]);

  useEffect(() => {
    if (!streaming) return;
    let current = true;
    let timer: number | undefined;
    async function poll() {
      await refresh();
      if (current) timer = window.setTimeout(poll, 400);
    }
    timer = window.setTimeout(poll, 400);
    return () => { current = false; window.clearTimeout(timer); };
  }, [refresh, streaming]);

  useEffect(() => {
    let current=true;
    setRecommendations([]);
    if (workspace !== undefined) void api.runtimeRecommend(workspace).then((found) => {
      if (current) setRecommendations(found);
    }).catch(() => {if (current) setRecommendations([]);});
    return () => {current=false;};
  },[workspace]);

  return <details className="card stack" onToggle={(event) => {
    const open = event.currentTarget.open;
    setExpanded(open);
    if (open) void refresh();
  }}><summary>Terminal · {terminalLabel(records.map((record) => record.state), status?.available, statusFailed)}</summary>
    {error && <p className="error-text" role="alert">{error}</p>}
    {status && <p className="subtle">{status.guest} · {status.detail}</p>}
    {recommendations.map((item) => <p className="subtle" key={item.project}>
      {item.project} · {item.indicators.join(", ")} · {item.profile ?? "No runtime profile"}
    </p>)}
    {commands.map((command) => <details key={command.id}>
      <summary>Command proposal #{command.id}</summary>
      <p>{command.reason}</p>
      <pre className="agent-code">{command.after}</pre>
      <CommandInputReview command={command} act={act} onChange={refresh} />
    </details>)}
    {records.map((record) => <details key={record.id} open={record === records[0] || undefined}>
      <summary>{record.state.replaceAll("_", " ")} · {record.profile} · {record.command.executable} {record.command.args.join(" ")}
        {record.exit_code !== null && ` · Exit ${record.exit_code}`}{record.duration_ms !== null && ` · ${record.duration_ms} ms`}</summary>
      <p className="subtle">Snapshot {record.snapshot} · Cleanup {record.cleanup}
        {record.verified && " · Execution evidence verified"}{record.truncated && " · Output truncated"}</p>
      {record.expected_tests !== null && <p className="subtle">Reported tests {record.observed_tests ?? "unknown"} · Expected at least {record.expected_tests}</p>}
      {mayReviewReport(record.state, record.cleanup) && <ArtifactReview id={record.id} />}
      {record.verified && <button className="button" disabled={saved.includes(record.id)} onClick={() => {
        void api.runtimeSaveEvidence(record.id).then(() => setSaved((current) => [...current,record.id])).catch((reason) => setError(String(reason)));
      }}>{saved.includes(record.id) ? "Evidence saved" : "Save result to project memory"}</button>}
      {record.diagnostic && <p className="error-text">{record.diagnostic}</p>}
      {record.state === "interrupted" && <p>Review the preserved evidence. A new snapshot and approval are required to run again.</p>}
      {canCancelCommand(record.state) && <button className="button" onClick={() => {
        void api.runtimeCancel(record.id).then(refresh).catch((reason) => setError(String(reason)));
      }}>Cancel command</button>}
      {record.stdout && <><strong>stdout</strong><pre className="agent-code">{record.stdout}</pre></>}
      {record.stderr && <><strong>stderr</strong><pre className="agent-code">{record.stderr}</pre></>}
      {!!(record.stdout || record.stderr) && <button className="button" onClick={() => {
        void navigator.clipboard.writeText(`stdout\n${record.stdout}\nstderr\n${record.stderr}`).catch((reason) => setError(String(reason)));
      }}>Copy output</button>}
    </details>)}
  </details>;
}

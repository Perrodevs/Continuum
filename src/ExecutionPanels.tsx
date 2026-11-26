import { useEffect, useState, type FormEvent } from "react";
import { api, type AgentProposal, type AgentRun, type CommandInputs, type ExecutionBackends, type GroupObservation } from "./api";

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
      <strong>{task.title} · {task.state.replaceAll("_", " ")}</strong>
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
        <label>File evidence<select value={proposal} onChange={(event) => setProposal(event.target.value)}>
          <option value="">Use subtask evidence</option>
          {run.proposals.filter((item) => item.kind === "file" && ["pending", "applied"].includes(item.state) && !run.tasks.some((task) => task.proposal_id === item.id))
            .map((item) => <option key={item.id} value={item.id}>{item.path}</option>)}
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

export function BackendDiagnostics() {
  const {result, error} = useBackends();
  return <details className="card stack records" open><summary>Execution backend</summary>
    {error && <p className="error-text">{error}</p>}
    {result && <>
      <p className="subtle">{result.host_platform} · {result.architecture} · {result.reason}</p>
      <ul>{result.candidates.map((item) => <li key={item.name}><strong>{item.name} · {item.availability}</strong><p className="subtle">{item.note}</p></li>)}</ul>
    </>}
  </details>;
}

function CommandInputReview({command}: {command: AgentProposal}) {
  const [selection, setSelection] = useState("");
  const [manifest, setManifest] = useState<CommandInputs>();
  const [changed, setChanged] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const paths = selection.split("\n").map((path) => path.trim()).filter(Boolean);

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

  return <form className="stack records" onSubmit={(event) => void inspect(event)}>
    <label>Input files, one workspace-relative path per line
      <textarea rows={3} value={selection} disabled={busy} maxLength={22_000} onChange={(event) => {
        setSelection(event.target.value); setManifest(undefined); setChanged(false); setError("");
      }} />
    </label>
    <button className="button self-start" disabled={busy || !paths.length || paths.length > 64}>
      {manifest ? "Recheck selected files" : "Inspect selected files"}
    </button>
    <p className="subtle">Read-only review. The command stays blocked.</p>
    {error && <p className="error-text" role="alert">{error}</p>}
    {changed && <p className="error-text" role="status">Inputs changed since the last review.</p>}
    {manifest && <div className="stack">
      <p className="subtle">{manifest.files.length} files · {manifest.total_bytes} bytes</p>
      <pre className="agent-code">SHA-256 {manifest.fingerprint}</pre>
      <ul>{manifest.files.map((file) => <li key={file.path}>
        <strong>{file.path}</strong><div className="subtle path">{file.bytes} bytes · {file.sha256}</div>
      </li>)}</ul>
    </div>}
  </form>;
}

export function TerminalPanel({proposals}: {proposals: AgentProposal[]}) {
  const {result, error} = useBackends();
  const commands = proposals.filter((proposal) => proposal.kind === "command");
  return <details className="card stack"><summary>Terminal · {result?.can_execute ? "Available" : "Blocked"}</summary>
    {error && <p className="error-text">{error}</p>}
    {result && <p className="subtle">{result.reason}</p>}
    {commands.map((command) => <details key={command.id}>
      <summary>Command proposal #{command.id} · {command.state}</summary>
      <p>{command.reason}</p>
      <pre className="agent-code">{command.after}</pre>
      <CommandInputReview command={command} />
    </details>)}
  </details>;
}

import { tokenLabel } from "./integrityView";
import { useEffect, useRef, useState } from "react";
import { api, providers, type Backup, type BackupPolicy, type CheckpointReview, type Compaction, type ContextRun, type Incident, type Task, type Thresholds } from "./api";

type Report = (reason: unknown) => void;

export function TasksPanel({ session, hasWorkspace, refresh, report }: {
  session: number; hasWorkspace: boolean; refresh: () => void; report: Report;
}) {
  const [tasks, setTasks] = useState<Task[]>([]);
  const [title, setTitle] = useState("");
  const [files, setFiles] = useState("");
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    let mounted = true;
    void Promise.all([api.tasks(session), api.trackedFiles(session)]).then(([tasks, paths]) => {
      if (mounted) { setTasks(tasks); setFiles(paths.join("\n")); }
    }).catch(report);
    return () => { mounted = false; };
  }, [session, report]);

  function change(id: number | null, title: string, done: boolean) {
    setBusy(true);
    void api.saveTask(session, id, title, done).then(() => api.tasks(session)).then((tasks) => {
      setTasks(tasks); if (id === null) setTitle(""); refresh();
    }).catch(report).finally(() => setBusy(false));
  }
  return <details className="task-drawer">
    <summary>Tasks <span className="subtle">{tasks.filter((task) => task.done).length} / {tasks.length}</span></summary>
    <div className="stack drawer-content">
      {tasks.map((task) => <label className="check-label task-check" key={task.id}><input type="checkbox" disabled={busy}
        checked={task.done} onChange={(event) => change(task.id, task.title, event.target.checked)} />{task.title}</label>)}
      <form className="inline-actions" onSubmit={(event) => { event.preventDefault(); change(null, title, false); }}>
        <label className="flex-1"><input aria-label="New task" placeholder="Add a planning task" required maxLength={240} value={title} onChange={(event) => setTitle(event.target.value)} /></label>
        <button className="button" disabled={busy}>Add task</button>
      </form>
      {hasWorkspace && <form className="stack" onSubmit={(event) => {
        event.preventDefault();
        setBusy(true);
        void api.track(session, files.split("\n").map((path) => path.trim()).filter(Boolean))
          .then(refresh).catch(report).finally(() => setBusy(false));
      }}>
        <label>Files to verify at recovery<textarea rows={3} placeholder="One workspace-relative path per line" value={files}
          onChange={(event) => setFiles(event.target.value)} /></label>
        <button className="button self-start" disabled={busy}>Save workspace baseline</button>
      </form>}
    </div>
  </details>;
}

export function ContextInspector({ session, revision, close, memory, report }: {
  session: number | null; revision: number; close: () => void; memory: () => void; report: Report;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [runs, setRuns] = useState<ContextRun[]>([]);
  const [versions, setVersions] = useState<Compaction[]>([]);
  const [compacting,setCompacting] = useState(false);
  const [compactStatus,setCompactStatus] = useState("");
  const [selection, setSelection] = useState<number | null>(null);
  const [failure, setFailure] = useState("");
  useEffect(() => { dialog.current?.showModal(); }, []);
  useEffect(() => {
    if (session === null) return;
    let mounted = true;
    void Promise.all([api.contextRuns(session), api.compactions(session)]).then(([runs, versions]) => {
      if (mounted) { setRuns(runs); setVersions(versions); }
    }).catch((reason) => { if (mounted) { setFailure(String(reason)); report(reason); } });
    return () => { mounted = false; };
  }, [session, revision, report]);
  const run = runs.find((item) => item.message_id === selection) ?? runs[0];
  const usage = run?.usage;
  const categories = usage ? [
    ["System", usage.system], ["Personality", usage.personality ?? 0], ["Conversation", usage.conversation], ["Retrieved memory", usage.memories],
    ["Tasks", usage.tasks], ["Compaction", usage.summary], ["Tool results", 0], ["Attachments", 0], ["Reserved output", usage.reserved],
  ] as const : [];
  return <dialog ref={dialog} aria-labelledby="context-inspector-title" onClose={close} className="inspector-dialog">
    <div className="toolbar"><h2 id="context-inspector-title">Context Inspector</h2><button className="button" onClick={() => dialog.current?.close()}>Close</button></div>
    {failure && <p role="alert">{failure}</p>}
    {!run && <p className="subtle">Send a message to record a context breakdown.</p>}
    {run && usage && <>
      <label>Request<select value={run.message_id} onChange={(event) => setSelection(Number(event.target.value))}>
        {runs.map((row) => <option key={row.message_id} value={row.message_id}>#{row.message_id} · {row.created_at} UTC · {row.model}</option>)}
      </select></label>
      <p className="subtle">{providers[run.provider]} · {run.model} · {usage.limit.toLocaleString()} token limit · {usage.stage}</p>
      <p className="subtle">{run.input_tokens === null ? `${tokenLabel(usage.count_kind)} input: ${usage.estimated.toLocaleString()}` : `Reported input: ${run.input_tokens.toLocaleString()}`}
        {run.input_tokens !== null && <>{" · "}{tokenLabel(usage.count_kind)} before request: {usage.estimated.toLocaleString()} · Δ {run.input_tokens - usage.estimated}</>}
        {" · "}{run.output_tokens === null ? `Estimated visible output: ${run.estimated_output ?? "—"}` : `Reported output: ${run.output_tokens.toLocaleString()}`}
        {" · "}{Math.max(0, usage.limit - usage.estimated - usage.reserved).toLocaleString()} estimated tokens free after reserve</p>
      {usage.before_compaction !== undefined && <p className="subtle">Estimated candidate input {usage.before_compaction.toLocaleString()} → {usage.estimated.toLocaleString()} admitted · {(usage.usable ?? usage.limit - usage.reserved).toLocaleString()} usable input tokens</p>}
      {usage.stage === "fallback" && <p role="status">Compaction was deferred or could not be saved. Continuum used bounded history and retained the original records.</p>}
      {usage.personality_omitted && <p role="status">The personality preference did not fit this request. Your saved selection is unchanged.</p>}
      <div className="token-chart" aria-label="Pre-request token breakdown">{categories.map(([name, tokens]) => <div key={name}>
        <span>{name}</span><progress value={tokens} max={usage.limit} aria-label={name} /><strong>{tokens.toLocaleString()}</strong>
      </div>)}</div>
      {usage.semantic_fallback && <p className="subtle">Semantic retrieval was unavailable. Keyword retrieval remained available.</p>}
      <details><summary>Memory included · {run.memory_refs.length}</summary>
        {run.memory_refs.map((item) => <p key={item.id} className="subtle" title={item.checksum}>#{item.id} · {item.pinned ? "Pinned" : item.method === "semantic" ? "Semantic" : "Keyword"} · SHA-256 {item.checksum.slice(0, 12)}…</p>)}
        <button className="button" onClick={memory}>Open Memory Core</button>
      </details>
    </>}
    {session !== null && <button className="button" disabled={compacting} onClick={() => {
      setCompacting(true); setFailure(""); setCompactStatus("");
      void api.compactContext(session).then(versions => {
        setVersions(versions); setCompactStatus("Context snapshot ready for the next request.");
      }).catch(reason => setFailure(String(reason))).finally(() => setCompacting(false));
    }}>{compacting ? "Compacting context…" : "Compact Context"}</button>}
    {compactStatus && <p role="status">{compactStatus}</p>}
      <details><summary>Compaction history · {versions.length}</summary>
        {versions.map((version) => <details key={version.id}><summary>Version {version.version} · {version.id === run?.compaction_id ? "used in this request" : version.created_at}</summary>
          {version.summary && version.summary.tasks.length > 0 && <p className="subtle">Captured tasks: {version.summary.tasks.map((task) =>
            `${task.done ? "done" : "pending"} · ${task.title}`).join("; ")}</p>}
          {version.summary?.agent && <section className="stack">
            <strong>Agent continuation · {version.summary.agent.stage}</strong>
            <p>{version.summary.agent.objective}</p>
            {version.summary.agent.requirements?.files.map(path => <code key={path}>{path}</code>)}
            {version.summary.agent.requirements?.commands.map(command => <code key={JSON.stringify(command)}>{JSON.stringify([command.executable,...command.args])}</code>)}
            {version.summary.agent.tasks.map(task => <p key={task.id}>{task.verified ? "Verified" : "Pending"} · {task.title}</p>)}
          </section>}
          {version.summary ? version.summary.excerpts.map((excerpt) => <p key={excerpt.message_id} className="source-excerpt">
            <strong>{excerpt.section} · message #{excerpt.message_id} · {excerpt.role}</strong>{excerpt.text}
          </p>) : <p className="subtle">Integrity or source validation failed.</p>}
        </details>)}
      </details>
  </dialog>;
}

export function CheckpointDetails({ review }: { review: CheckpointReview }) {
  const before = review.snapshot.workspace_state;
  return <div className="stack">
    <p className={review.state === "matches" ? "success" : "subtle"}>Workspace: {
      { matches: "tracked evidence matches", changed: "changes detected", unverified: "could not verify", no_workspace: "no workspace attached" }[review.state]
    }</p>
    <p className="subtle">Operation: {review.snapshot.operation} · Included memories: {review.snapshot.memory_ids.map((id) => `#${id}`).join(", ") || "none recorded"}</p>
    {review.snapshot.tasks.map((task) => <p className="subtle" key={task.id}>{task.done ? "Done" : "Pending"} · {task.title}</p>)}
    {before && <details><summary>Compare saved and current fingerprints</summary>
      <p className="subtle">Git HEAD/ref: {before.git_head ?? "Unavailable"} → {review.current?.git_head ?? "Unavailable"}</p>
      <p className="subtle">Git index: {before.git_index ?? "Unavailable"} → {review.current?.git_index ?? "Unavailable"}</p>
      {before.files.map((file) => <p className="subtle path" key={file.path}>{file.path}: {file.sha256 ?? "Unavailable"} → {review.current?.files.find((current) => current.path === file.path)?.sha256 ?? "Unavailable"}</p>)}
    </details>}
  </div>;
}

export function RecoveryDialog({ incidents, action, review }: {
  incidents: Incident[]; action: (incident: Incident, resume: boolean, newSession?: boolean) => Promise<void>;
  review: (id: number) => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  useEffect(() => { if (incidents.length && !dialog.current?.open) dialog.current?.showModal(); }, [incidents.length]);
  const incident = incidents[0];
  if (!incident) return null;
  const run = (resume: boolean, newSession = false) => {
    setBusy(true); setError("");
    void action(incident, resume, newSession).catch((reason) => setError(String(reason))).finally(() => setBusy(false));
  };
  return <dialog ref={dialog} aria-labelledby="session-recovery-title" onCancel={(event) => event.preventDefault()} className="inspector-dialog">
    <h2 id="session-recovery-title">Interrupted session</h2>
    <p className="subtle">Continuum saved the conversation and partial response. Resume checks the recorded workspace evidence first.</p>
    {error && <p role="alert" className="error-text">{error}</p>}
    <div className="inline-actions wrap-actions">
      <button className="button accent" disabled={busy || incident.checkpoint_id === null} onClick={() => run(true)}>Resume session</button>
      <button className="button" disabled={busy || incident.checkpoint_id === null} onClick={() => { dialog.current?.close(); review(incident.checkpoint_id!); }}>Review checkpoint</button>
      <button className="button" disabled={busy} onClick={() => run(false)}>Open conversation</button>
      <button className="button" disabled={busy} onClick={() => run(false, true)}>Start a new session</button>
    </div>
  </dialog>;
}

export function BackupSettings({ restored, report }: { restored: () => void; report: Report }) {
  const [embedding, setEmbedding] = useState("");
  const [policy, setPolicy] = useState<BackupPolicy>({ interval_hours: 0, keep: 7 });
  const [thresholds, setThresholds] = useState<Thresholds>({ warn: 70, prepare: 80, compact: 85, automatic:true });
  const [history, setHistory] = useState<Backup[]>([]);
  const [selected, setSelected] = useState("");
  const [confirm, setConfirm] = useState("");
  const [notice, setNotice] = useState("");
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    void Promise.all([api.backupPolicy(), api.backupHistory(), api.thresholds(), api.embeddingModel()])
      .then(([policy, history, thresholds, model]) => { setPolicy(policy); setHistory(history); setThresholds(thresholds); setEmbedding(model); }).catch(report);
  }, [report]);
  async function run(operation: () => Promise<string>) {
    setBusy(true); setNotice("");
    try { setNotice(await operation()); setHistory(await api.backupHistory()); }
    catch (reason) { report(reason); }
    finally { setBusy(false); }
  }
  return <div className="stack records">
    <form className="card stack" onSubmit={(event) => { event.preventDefault(); void run(async () => { await api.saveEmbeddingModel(embedding); return "Embedding model saved."; }); }}>
      <strong>Semantic retrieval</strong>
      <label>Local LM Studio embedding model ID (optional)<input maxLength={250} value={embedding} placeholder="Leave empty for keyword retrieval" onChange={(event) => setEmbedding(event.target.value)} /></label>
      <p className="subtle">With relevant memory enabled, Continuum sends the prompt and a limited set of matching-scope candidates to LM Studio on this Mac.</p>
      <button className="button self-start" disabled={busy}>Save embedding model</button>
    </form>
    <form className="card stack" onSubmit={(event) => { event.preventDefault(); void run(async () => { await api.saveThresholds(thresholds); return "Context thresholds saved."; }); }}>
      <strong>AutoCompact</strong>
      <label><input type="checkbox" checked={thresholds.automatic} onChange={event => setThresholds({...thresholds, automatic:event.target.checked})} /> Compact history automatically</label>
      <div className="field-grid">
        {([["warn", "Warn (%)"], ["prepare", "Auto compact (%)"], ["compact", "Budget review (%)"]] as const).map(([key, label]) =>
          <label key={key}>{label}<input type="number" required min={25} max={100} value={thresholds[key]} onChange={(event) => setThresholds({ ...thresholds, [key]: Number(event.target.value) })} /></label>)}
      </div>
      <button className="button self-start" disabled={busy}>Save thresholds</button>
    </form>
    <form className="card stack" onSubmit={(event) => { event.preventDefault(); void run(async () => { await api.saveBackupPolicy(policy); return "Backup schedule saved."; }); }}>
      <strong>Automatic backups</strong>
      <div className="field-grid">
        <label>Every N hours (0 disables)<input type="number" required min={0} max={720} value={policy.interval_hours} onChange={(event) => setPolicy({ ...policy, interval_hours: Number(event.target.value) })} /></label>
        <label>Keep N automatic backups<input type="number" required min={1} max={50} value={policy.keep} onChange={(event) => setPolicy({ ...policy, keep: Number(event.target.value) })} /></label>
      </div>
      <p className="subtle">Runs while Continuum is open. The retention limit removes older automatic copies.</p>
      <button className="button self-start" disabled={busy}>Save schedule</button>
    </form>
    <div className="card stack">
      <div className="toolbar"><strong>Backup history</strong><button className="button accent" disabled={busy} onClick={() => void run(api.backup)}>Create backup</button></div>
      <label>Backup<select value={selected} onChange={(event) => { setSelected(event.target.value); setConfirm(""); }}>
        <option value="">Select a backup</option>{history.map((item) => <option key={item.name} value={item.name}>
          {item.kind} · {new Date(item.created_unix * 1_000).toLocaleString()} · {Math.round(item.bytes / 1024)} KiB
        </option>)}
      </select></label>
      <div className="inline-actions wrap-actions">
        <button className="button" disabled={!selected || busy} onClick={() => void run(async () => { await api.validateBackup(selected); return "Backup passed validation."; })}>Validate</button>
        <button className="button danger" disabled={!selected || busy} onClick={() => {
          if (confirm !== selected) { setConfirm(selected); return; }
          setConfirm("");
          void run(async () => {
            const path = await api.restoreBackup(selected);
            setPolicy(await api.backupPolicy()); setThresholds(await api.thresholds()); setEmbedding(await api.embeddingModel()); restored();
            return `Database restored. Safety backup: ${path}`;
          });
        }}>{selected && confirm === selected ? "Confirm database replacement" : "Restore backup"}</button>
      </div>
      {confirm && <p className="subtle">Restoration replaces the current database after making a safety copy. An older backup may contain memories you later deleted. Approve workspace access and enable automatic memory again if you want them.</p>}
      {notice && <p className="success path" role="status">{notice}</p>}
    </div>
  </div>;
}

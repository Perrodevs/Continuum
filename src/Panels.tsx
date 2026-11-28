import { open } from "@tauri-apps/plugin-dialog";
import { tokenLabel } from "./integrityView";
import { BackupSettings, CheckpointDetails } from "./ContinuityPanels";
import { useEffect, useRef, useState, type FormEvent, type ReactNode } from "react";
import {
  Activity, ArrowLeft, Brain, Check, ChevronRight, Cpu, Database, FileText, Folder, FolderOpen, History,
  Plus, RefreshCw, Search, ShieldCheck, X,
} from "lucide-react";
import { api, providers, type Audit, type Checkpoint, type CheckpointReview, type Conversation, type Entry, type Memory, type MemoryDetails, type MemoryReceipt, type MemoryRevision, type ModelConfig, type ModelMetadata, type Provider, type Status, type Workspace } from "./api";

type Report = (reason: unknown) => void;
type Shared = { refresh: () => void; report: Report };
type WithWorkspaces = Shared & { workspaces: Workspace[] };

function Panel({ title, description, children }: { title: string; description: string; children: ReactNode }) {
  return <section className="panel"><h1>{title}</h1><p className="subtle panel-description">{description}</p>{children}</section>;
}

export function ModelsPanel({ config, setConfig, report, discover, selected, refresh }: {
  config: ModelConfig; setConfig: (config: ModelConfig) => void; report: Report; selected: number | null; refresh: () => void;
  discover: typeof api.discoverModels;
}) {
  const [draft, setDraft] = useState(config);
  const [models, setModels] = useState<string[]>([]);
  const [attempt, setAttempt] = useState(0);
  const [metadata, setMetadata] = useState<ModelMetadata | null>(null);
  const [tokenizer, setTokenizer] = useState("");
  const [confirmTokenizer, setConfirmTokenizer] = useState(false);
  const [focusRevision, setFocusRevision] = useState(0);

  useEffect(() => {
    const refreshOnFocus = () => setFocusRevision((value) => value + 1);
    window.addEventListener("focus", refreshOnFocus);
    return () => window.removeEventListener("focus", refreshOnFocus);
  }, []);

  useEffect(() => {
    let current=true;
    setConfirmTokenizer(false);
    if (!draft.model) { setTokenizer(""); return; }
    void api.tokenizerStatus(draft).then((kind) => { if (current) setTokenizer(kind); }).catch(() => {
      if (current) setTokenizer("estimated");
    });
    return () => { current=false; };
  }, [draft.provider, draft.model, draft.endpoint, attempt]);
  const [connection, setResult] = useState("Checking connection…");
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState(false);
  useEffect(() => {
    let cancelled = false;
    setModels([]);
    setResult("Checking connection…");
    void discover(draft.provider, draft.endpoint).then((results) => {
      if (cancelled) return;
      setModels(results);
      setResult(results.length ? `Server online · ${results.length} models listed` : "Server online · no models listed");
    }).catch((reason) => {
      if (cancelled) return;
      setResult(`Couldn’t reach ${providers[draft.provider]}. Check that its local server is running. ${String(reason)}`);
    });
    return () => { cancelled = true; };
  }, [draft.provider, draft.endpoint, attempt, discover, focusRevision]);
  useEffect(() => {
    setMetadata(null);
    if (!draft.model) return;
    let current = true;
    void api.metadata(draft).then((info) => { if (current) setMetadata(info); }).catch(() => {});
    return () => { current = false; };
  }, [draft.provider, draft.model, draft.endpoint, attempt, focusRevision]);

  function save(event: FormEvent) {
    event.preventDefault();
    setSaving(true);
    void api.saveConfig(draft, selected).then(() => { setConfig(draft); setSaved(true); refresh(); }).catch(report).finally(() => setSaving(false));
  }
  const detectedContext = Math.min(1_048_576, metadata?.loaded_context ?? Infinity, metadata?.maximum ?? Infinity);
  const hasDetectedContext = metadata?.loaded_context != null || metadata?.maximum != null;
  const effectiveContext = Math.min(draft.context_limit, detectedContext);
  return <Panel title="Models" description="Choose the app that runs your models, then select which model Continuum should use. Start the local server in LM Studio or Ollama first.">
    <div className="provider-grid">
      {(Object.keys(providers) as Provider[]).map((provider) => <button key={provider} className={"provider-card " + (draft.provider === provider ? "selected" : "")} aria-pressed={draft.provider === provider}
        onClick={() => { setSaved(false); setDraft((previous) => ({ ...previous, provider, model: provider === config.provider ? config.model : "" })); }}>
        <Cpu size={20} /><span><strong>{providers[provider]}</strong><small>{provider === "lm_studio" ? "127.0.0.1:1234" : provider === "ollama" ? "127.0.0.1:11434" : "Local /v1 endpoint"}</small></span>
        {draft.provider === provider && <Check size={17} aria-hidden="true" />}
      </button>)}
    </div>
    <form className="card stack" onSubmit={save}>
      <div className="toolbar"><span className="subtle" role="status">{connection}</span><button type="button" className="button" onClick={() => setAttempt((value) => value + 1)}><RefreshCw size={14} /> Test connection</button></div>
      {draft.provider === "compatible" && <label>Loopback endpoint<input placeholder="http://127.0.0.1:1234/v1" value={draft.endpoint ?? ""}
        onChange={(event) => { setSaved(false); setDraft({ ...draft, endpoint: event.target.value || null, model: "" }); }} /></label>}
      <label>Model<select value={draft.model} onChange={(event) => { setSaved(false); setDraft({ ...draft, model: event.target.value }); }}>
        <option value="">Select a model</option>
        {draft.model && !models.includes(draft.model) && <option value={draft.model}>{draft.model} (saved)</option>}
        {models.map((model) => <option key={model}>{model}</option>)}
      </select></label>
      {metadata && <div className="toolbar">
        <span className="subtle">{metadata.family && `${metadata.family} · `}Model maximum: {metadata.maximum?.toLocaleString() ?? "unknown"} · Loaded: {metadata.loaded_context?.toLocaleString() ?? "unknown"} · Tools: {metadata.tools === null ? "unknown" : metadata.tools ? "advertised" : "unsupported"}</span>
        {hasDetectedContext && detectedContext >= 1024 && <button type="button" className="button" onClick={() => {
          setSaved(false); setDraft({ ...draft, context_limit: detectedContext });
        }}>Use detected limit</button>}
      </div>}
      <details className="model-tuning" onInvalidCapture={(event) => { event.currentTarget.open = true; }}>
        <summary>Context and tokenizer settings</summary>
        <div className="stack">
          {draft.model && <div className="toolbar wrap-actions">
            <span className="subtle">{tokenLabel(tokenizer)}</span>
            <div className="inline-actions wrap-actions">
              <button type="button" className="button" onClick={() => void (async () => {
                try {
                  const path=await open({ multiple:false,filters:[{ name:"Tokenizer JSON",extensions:["json"] }] });
                  if (typeof path==="string") { await api.importTokenizer(draft,path); setAttempt((value)=>value+1); }
                } catch (reason) { report(reason); }
              })()}>Import tokenizer.json</button>
              {tokenizer !== "estimated" && <button type="button" className="button" onClick={() => {
                if (!confirmTokenizer) { setConfirmTokenizer(true); return; }
                void api.clearTokenizer(draft).then(() => setAttempt((value)=>value+1)).catch(report);
              }}>{confirmTokenizer ? "Confirm remove tokenizer" : "Use estimates"}</button>}
            </div>
          </div>}
          <label>Context limit<input type="number" value={draft.context_limit || ""} required min={1024} max={1048576}
            onChange={(event) => { setSaved(false); setDraft({ ...draft, context_limit: Number(event.target.value) }); }} /></label>
          <label>Output reserve (optional)<input type="number" min={64} max={524288} value={draft.output_limit ?? ""} placeholder="Automatic"
            onChange={(event) => { setSaved(false); setDraft({ ...draft, output_limit: event.target.value ? Number(event.target.value) : null }); }} /></label>
          <p className="subtle">{hasDetectedContext && effectiveContext < 1024
            ? "This provider reports a context below Continuum’s minimum. Increase its context or choose another model."
            : hasDetectedContext && effectiveContext < draft.context_limit
              ? `Effective context: ${effectiveContext.toLocaleString()} tokens with the provider’s reported limits.`
              : "Continuum estimates prompt size and uses the lower limit when your provider reports one."}</p>
        </div>
      </details>
      <div className="toolbar"><button className="button accent" disabled={saving}>{saved ? "Saved" : "Save model"}</button></div>
    </form>
    <p className="subtle footnote">Compatible endpoints are local and unauthenticated. Agent Plan uses text only.</p>
  </Panel>;
}

export function WorkspacesPanel({ workspaces, selected, setSelected, addWorkspace, report }: {
  workspaces: Workspace[]; selected: number | null; setSelected: (id: number) => void;
  addWorkspace: () => Promise<void>; report: Report;
}) {
  const [location, setLocation] = useState<{ workspace: number; path: string } | null>(null);
  const path = location && location.workspace === selected ? location.path : ".";
  const setPath = (path: string) => { if (selected !== null) setLocation({ workspace: selected, path }); };
  const [listing, setListing] = useState<{ workspace: number; path: string; entries: Entry[] } | null>(null);
  const [file, setFile] = useState<{ workspace: number; path: string; name: string; content: string } | null>(null);
  const request = useRef(0);
  const current = workspaces.find((workspace) => workspace.id === selected);
  const entries = listing?.workspace === selected && listing.path === path ? listing.entries : null;
  useEffect(() => {
    let cancelled = false;
    setListing(null);
    setFile(null);
    request.current += 1;
    if (!current?.read_enabled) return;
    void api.entries(current.id, path).then(
      (entries) => { if (!cancelled) setListing({ workspace: current.id, path, entries }); },
      (reason) => {
        if (cancelled) return;
        setListing({ workspace: current.id, path, entries: [] });
        report(reason);
      },
    );
    return () => { cancelled = true; request.current += 1; };
  }, [current?.id, current?.read_enabled, path, report]);
  function inspect(item: Entry) {
    if (!current) return;
    const next = path === "." ? item.name : `${path}/${item.name}`;
    if (item.directory) { setPath(next); return; }
    const version = ++request.current;
    void api.readFile(current.id, next).then((content) => {
      if (version === request.current) setFile({ workspace: current.id, path, name: item.name, content });
    }).catch((reason) => { if (version === request.current) report(reason); });
  }
  return <Panel title="Workspaces" description="Add an existing folder on your Mac to browse its files and keep project memory together. You control file access in Permissions.">
    <div className="toolbar action-bar"><span className="subtle">{workspaces.length} registered</span><button className="button accent" onClick={() => void addWorkspace()}><Plus size={16} /> Add folder</button></div>
    {!workspaces.length && <div className="empty-card"><FolderOpen size={24} /><strong>No workspaces yet</strong><p>Add a project folder to start.</p></div>}
    <div className="stack">{workspaces.map((workspace) => <button key={workspace.id} className={"row row-button " + (selected === workspace.id ? "selected" : "")}
      onClick={() => { setLocation(null); setSelected(workspace.id); }}>
      <Folder size={19} /><span><strong>{workspace.name}</strong><small>{workspace.root}</small></span><ChevronRight size={16} />
    </button>)}</div>
    {current && <div className="card stack browser">
      <div className="toolbar"><strong>{current.name} {path !== "." && `/ ${path}`}</strong>
        {path !== "." && <button className="button" onClick={() => setPath(path.includes("/") ? path.slice(0, path.lastIndexOf("/")) : ".")}><ArrowLeft size={14} /> Parent folder</button>}
      </div>
      {!current.read_enabled ? <p className="subtle">Grant read access for this folder in Permissions.</p>
        : entries === null ? <p className="subtle">Reading folder…</p>
        : entries.length ? <div className="file-list">{entries.map((item) => <button key={item.name} className="file-row" onClick={() => inspect(item)}>
          {item.directory ? <Folder size={15} /> : <FileText size={15} />}{item.name}</button>)}</div> : <p className="subtle">No previewable entries.</p>}
      {file?.workspace === current.id && file.path === path && current.read_enabled && <div className="file-preview"><div className="toolbar"><strong>{file.name}</strong><button className="icon" title="Close preview" onClick={() => setFile(null)}><X size={16} /></button></div><pre>{file.content}</pre></div>}
    </div>}
  </Panel>;
}

const categories = ["note", "objective", "requirement", "decision", "stack", "file", "feature", "bug", "task", "milestone", "identity", "preference", "instruction", "convention"];
const blankMemory: MemoryDetails = { category: "note", importance: 3, verification: "unverified", topic: "", source: "", related: [] };

export function MemoryPanel({ workspaces, refresh, report, context, checkpoints, diagnostics }: WithWorkspaces & { context: () => void; checkpoints: () => void; diagnostics: () => void }) {
  const [auto, setAuto] = useState<boolean | null>(null);
  const [receiptList, setReceiptList] = useState<{ id: number; items: MemoryReceipt[] } | null>(null);
  useEffect(() => {
    let current = true;
    void api.automaticMemory().then((value) => { if (current) setAuto(value); }).catch(report);
    return () => { current = false; };
  }, [report]);
  const [scope, setScope] = useState<number | null>(null);
  const [search, setSearch] = useState("");
  const [records, setRecords] = useState<Memory[]>([]);
  const [body, setBody] = useState("");
  const [pinned, setPinned] = useState(false);
  const [editing, setEditing] = useState<number | null>(null);
  const [details, setDetails] = useState<MemoryDetails>(blankMemory);
  const [filter, setFilter] = useState("");
  const [verification, setVerification] = useState("");
  const [notice, setNotice] = useState("");
  const [revisions,setRevisions]=useState<{scope:number|null;id:number;items:MemoryRevision[]}|null>(null);
  const [retentionDays, setRetentionDays] = useState(180);
  const [pruneCount, setPruneCount] = useState<number | null>(null);
  const [askingExport, setAskingExport] = useState(false);
  const visible = records.filter((item) => (!filter || item.category === filter) && (!verification || item.verification === verification));
  const [deleting, setDeleting] = useState<number | null>(null);
  const [revision, setRevision] = useState(0);
  useEffect(() => {
    let cancelled = false;
    void api.memories(scope, search).then((items) => { if (!cancelled) setRecords(items); }).catch((reason) => {
      if (!cancelled) report(reason);
    });
    return () => { cancelled = true; };
  }, [scope, search, revision, report]);
  function reset() { setEditing(null); setBody(""); setPinned(false); setDeleting(null); setDetails(blankMemory); }
  async function transfer(direction: "import" | "export") {
    if (scope === null) return;
    try {
      if (direction === "export") {
        if (!askingExport) { setAskingExport(true); return; }
        setAskingExport(false);
        setNotice(await api.exportProject(scope));
      } else {
        const path = await open({ multiple: false, filters: [{ name: "Continuum memory", extensions: ["json"] }] });
        if (typeof path === "string") { setNotice(`Imported ${await api.importProject(scope, path)} unverified records.`); update(); }
      }
    } catch (reason) { report(reason); }
  }
  function update() { setRevision((value) => value + 1); refresh(); }
  return <Panel title="Memory Core" description="Review what Continuum remembers, inspect where each record came from, and manage personal and project memory.">
    <div className="inline-actions wrap-actions action-bar">
      <button className="button" onClick={context}>L1 Working / L2 Session</button>
      <button className="button accent" aria-current="page">L3 Project / L4 Long-term</button>
      <button className="button" onClick={checkpoints}>L5 Recovery</button>
      <button className="button" onClick={diagnostics}>Memory Integrity</button>
    </div>
    <section className="card action-bar stack" aria-label="Automatic memory">
      <label className="check-label"><input type="checkbox" checked={auto ?? false} disabled={auto === null}
        onChange={(event) => {
          const next = event.target.checked;
          void api.setAutomaticMemory(next).then(() => { setAuto(next); update(); }).catch(report);
        }} /> Remember lasting facts and preferences automatically</label>
      <p className="subtle">Explicit remember requests work with this off. Personal memory stays local to Continuum and is kept out of integrations.</p>
    </section>
    <div className="toolbar action-bar"><select aria-label="Memory scope" value={scope ?? ""} onChange={(event) => {
      reset(); setRecords([]); setPruneCount(null); setAskingExport(false); setNotice(""); setScope(event.target.value ? Number(event.target.value) : null);
    }}><option value="">Personal memory</option>{workspaces.map((item) => <option key={item.id} value={item.id}>{item.name}</option>)}</select>
      <div className="search-field"><Search size={15} /><input aria-label="Search memory" placeholder="Search memory" value={search} onChange={(event) => setSearch(event.target.value)} /></div>
    </div>
    <div className="inline-actions wrap-actions action-bar">
      <select aria-label="Filter by category" value={filter} onChange={(event) => setFilter(event.target.value)}><option value="">All categories</option>{categories.map((item) => <option key={item}>{item}</option>)}</select>
      <select aria-label="Filter by verification" value={verification} onChange={(event) => setVerification(event.target.value)}><option value="">All verification states</option>{["verified", "unverified", "disputed"].map((item) => <option key={item}>{item}</option>)}</select>
      <span className="subtle">{visible.length} visible · {records.filter((item) => item.pinned).length} pinned in these results</span>
    </div>
    <form className="card stack" onSubmit={(event) => {
      event.preventDefault();
      void api.saveMemory(scope, editing, body, pinned, details).then(() => { reset(); update(); }).catch(report);
    }}>
      <label>{editing === null ? "New memory" : "Edit memory"}<textarea rows={3} required placeholder="Add an instruction, decision, or project fact…" value={body} onChange={(event) => setBody(event.target.value)} /></label>
      <div className="field-grid">
        <label>Category<select value={details.category} onChange={(event) => setDetails({ ...details, category: event.target.value })}>{categories.map((item) => <option key={item}>{item}</option>)}</select></label>
        <label>Importance<input type="number" min={1} max={5} value={details.importance} required onChange={(event) => setDetails({ ...details, importance: Number(event.target.value) })} /></label>
        <label>Verification<select value={details.verification} onChange={(event) => setDetails({ ...details, verification: event.target.value })}>{["unverified", "verified", "disputed"].map((item) => <option key={item}>{item}</option>)}</select></label>
      </div>
      <details><summary>Source and relationships</summary><div className="field-grid">
        <label>Topic key<input placeholder="e.g. storage-engine" value={details.topic} maxLength={120} onChange={(event) => setDetails({ ...details, topic: event.target.value })} /></label>
        <label>Source reference<input placeholder="e.g. decision #12 or file path" value={details.source} maxLength={512} onChange={(event) => setDetails({ ...details, source: event.target.value })} /></label>
        <label>Related records<select multiple value={details.related.map(String)} onChange={(event) => setDetails({ ...details, related: Array.from(event.currentTarget.selectedOptions, (item) => Number(item.value)) })}>
          {details.related.filter((id) => !records.some((item) => item.id === id)).map((id) => <option key={id} value={id}>#{id}</option>)}
          {records.filter((item) => item.id !== editing).map((item) => <option key={item.id} value={item.id}>#{item.id} {item.body.slice(0, 40)}</option>)}
        </select></label>
      </div></details>
      <div className="toolbar"><label className="check-label"><input type="checkbox" checked={pinned} onChange={(event) => setPinned(event.target.checked)} /> Pin instruction</label>
        <div className="inline-actions">{editing !== null && <button type="button" className="button" onClick={reset}>Cancel</button>}<button className="button accent">Save memory</button></div></div>
    </form>
    <div className="stack records">{visible.map((record) => <article key={record.id} className="card memory-record">
      <div className="toolbar"><span className="subtle"><Brain size={14} /> #{record.id} · {record.category} · {record.verification === "disputed" ? "Needs review" : record.verification === "unverified" && record.user_statement ? "User-stated" : record.verification}{record.pinned ? " · Pinned" : ""}</span>
        <div className="inline-actions"><button className="button" onClick={() => { setEditing(record.id); setBody(record.body); setPinned(record.pinned); setDetails(record); }}>Edit</button>
          <button className="button danger" onClick={() => {
            if (deleting !== record.id) { setDeleting(record.id); return; }
            void api.deleteMemory(scope, record.id).then(() => { reset(); update(); }).catch(report);
          }}>{deleting === record.id ? "Confirm delete" : "Delete"}</button></div></div>
      <p>{record.body}</p>
      <label className="check-label"><input type="checkbox" checked={record.recall_enabled} onChange={(event) => {
        void api.setMemoryRecall(scope, record.id, event.target.checked).then(update).catch(report);
      }} /> Allow local context recall</label>
      <details><summary>Inspect source</summary>
        <p className="subtle">Source: {record.source || record.provenance} · Importance {record.importance}/5</p>
        <p className="subtle">Created {record.created_at} UTC · Updated {record.updated_at} UTC</p>
        {record.related.length > 0 && <p className="subtle">Related: {record.related.map((id) => `#${id}`).join(", ")}</p>}
        <button type="button" className="button" onClick={() => void api.memoryReceipts(record.id)
          .then((items) => setReceiptList({ id: record.id, items })).catch(report)}>Load persistence receipts</button>
        {receiptList?.id === record.id && (receiptList.items.length ? <ul>
          {receiptList.items.map((item) => <li key={item.id}>{item.kind} · {item.origin.replaceAll("_", " ")} · {item.created_at} UTC
            {item.conversation_id !== null && ` · Conversation #${item.conversation_id} · Message #${item.message_id ?? "removed"}`}</li>)}
        </ul> : <p className="subtle">No automatic receipts for this record.</p>)}
        <button className="button" onClick={() => void api.revisions(scope,record.id).then((items)=>setRevisions({scope,id:record.id,items})).catch(report)}>Load revisions</button>
        {revisions && revisions.scope===scope && revisions.id===record.id && (revisions.items.length ? revisions.items.map((revision)=> <details key={revision.id}>
          <summary>{revision.archived_at} UTC · {revision.verification}{revision.pinned ? " · Pinned" : ""}</summary>
          <p className="subtle">Source: {revision.source || revision.provenance}</p><p>{revision.body}</p>
        </details>) : <p className="subtle">No saved revisions.</p>)}
        {record.conflicts.length > 0 && <p className="error-text">Possible conflict on {record.topic}: {record.conflicts.map((id) => `#${id}`).join(", ")}</p>}
      </details>
    </article>)}</div>
    {!visible.length && <p className="subtle footnote">No records match this view.</p>}
    <details className="card records"><summary>Retention and transfer</summary>
      <div className="stack">
        {scope !== null && <div className="inline-actions wrap-actions">
          <button className="button" onClick={() => void transfer("import")}>Import project memory</button>
          <button className="button" onClick={() => void transfer("export")}>{askingExport ? "Confirm export of project notes" : "Export project memory"}</button>
        </div>}
        <div className="inline-actions wrap-actions">
          <label>Age in days (unverified and unpinned)<input type="number" min={1} max={3650} value={retentionDays} onChange={(event) => { setRetentionDays(Number(event.target.value)); setPruneCount(null); }} /></label>
          <button className="button" onClick={() => void api.retention(scope, retentionDays, false).then(setPruneCount).catch(report)}>Preview cleanup</button>
          {pruneCount !== null && <button className="button danger" disabled={!pruneCount} onClick={() => {
            void api.retention(scope, retentionDays, true).then((count) => { setPruneCount(null); setNotice(`Removed ${count} records.`); update(); }).catch(report);
          }}>Confirm deletion of {pruneCount} records</button>}
        </div>
        {notice && <p className="subtle path" role="status">{notice}</p>}
      </div>
    </details>
  </Panel>;
}

export function CheckpointsPanel({ conversations, selected, initial, refresh, report, openSession }: Shared & {
  conversations: Conversation[]; selected: number | null; initial: number | null; openSession: (id: number) => void;
}) {
  const [items, setItems] = useState<Checkpoint[]>([]);
  const [scope, setScope] = useState<number | null>(selected);
  const [label, setLabel] = useState("");
  const [detail, setDetail] = useState<{ id: number; review: CheckpointReview } | null>(null);
  const [confirm, setConfirm] = useState("");
  function inspect(id: number) {
    setDetail(null); setConfirm("");
    void api.reviewCheckpoint(id).then((review) => setDetail({ id, review })).catch(report);
  }
  useEffect(() => { if (initial !== null) void api.reviewCheckpoint(initial).then((review) => setDetail({ id: initial, review })).catch(report); }, [initial, report]);
  function load() { void api.checkpoints().then(setItems).catch(report); }
  useEffect(() => { void api.checkpoints().then(setItems).catch(report); }, [report]);
  return <Panel title="Checkpoints" description="Review saved chat and task progress, including what was available when work was interrupted.">
    <form className="card stack" onSubmit={(event) => {
      event.preventDefault();
      void api.addCheckpoint(scope, label).then(() => { setLabel(""); load(); refresh(); }).catch(report);
    }}>
      <label>Label<input value={label} required maxLength={120} placeholder="Checkpoint name" onChange={(event) => setLabel(event.target.value)} /></label>
      <div className="toolbar"><select aria-label="Checkpoint conversation" value={scope ?? ""} onChange={(event) => setScope(event.target.value ? Number(event.target.value) : null)}>
        <option value="">General checkpoint</option>{conversations.map((item) => <option key={item.id} value={item.id}>{item.title}</option>)}
      </select><button className="button accent"><Plus size={15} /> Create checkpoint</button></div>
    </form>
    {detail && <div className="card stack records">
      <div className="toolbar"><strong>Checkpoint #{detail.id}</strong><button className="button" onClick={() => setDetail(null)}>Close</button></div>
      <CheckpointDetails review={detail.review} />
      {detail.review.snapshot.session !== null && <div className="inline-actions wrap-actions">
        <button className="button" onClick={() => openSession(detail.review.snapshot.session!)}>Open conversation</button>
        <button className="button danger" disabled={!["matches", "no_workspace"].includes(detail.review.state)} onClick={() => {
          if (confirm !== "restore") { setConfirm("restore"); return; }
          void api.restoreCheckpoint(detail.id).then((id) => { refresh(); openSession(id); }).catch(report);
        }}>{confirm === "restore" ? "Confirm replacing the task list" : "Restore task snapshot"}</button>
      </div>}
    </div>}
    <div className="stack records">{items.map((item) => <article key={item.id} className="row"><History size={18} /><span>
      <strong>{item.label}</strong><small>{conversations.find((conversation) => conversation.id === item.conversation_id)?.title || "General"} · {item.created_at} UTC · {item.integrity ? "Verified" : "Legacy or invalid"}</small></span>
      {item.integrity && <button className="button" onClick={() => inspect(item.id)}>Review</button>}
      <button className="button danger" onClick={() => {
        if (confirm !== `delete-${item.id}`) { setConfirm(`delete-${item.id}`); return; }
        void api.deleteCheckpoint(item.id).then(() => { if (detail?.id === item.id) setDetail(null); setConfirm(""); load(); refresh(); }).catch(report);
      }}>{confirm === `delete-${item.id}` ? "Confirm delete" : "Delete"}</button></article>)}</div>
    {!items.length && <p className="subtle footnote">No checkpoints yet.</p>}
  </Panel>;
}

export function PermissionsPanel({ workspaces, refresh, report }: WithWorkspaces) {
  const [logs, setLogs] = useState<Audit[]>([]);
  useEffect(() => { void api.audit().then(setLogs).catch(report); }, [workspaces, report]);
  return <Panel title="Permissions" description="Review and revoke workspace access. Each project starts with file reads disabled.">
    <div className="stack">{workspaces.map((workspace) => <article key={workspace.id} className="row"><ShieldCheck size={18} />
      <span><strong>{workspace.name}</strong><small>{workspace.root}</small></span>
      <label className="check-label"><input type="checkbox" checked={workspace.read_enabled} onChange={(event) =>
        void api.setRead(workspace.id, event.target.checked).then(refresh).catch(report)} /> Allow reads</label>
    </article>)}</div>
    {!workspaces.length && <p className="subtle">Register a workspace to manage its access.</p>}
    <h2>Workspace activity</h2>
    <div className="stack">{logs.map((entry) => <div className="row" key={entry.id}><Activity size={16} /><span><strong>{entry.operation}</strong><small>
      {workspaces.find((workspace) => workspace.id === entry.workspace_id)?.name || "Workspace"} · {entry.created_at} UTC</small></span><span className="subtle">{entry.outcome}</span></div>)}</div>
    {!logs.length && <p className="subtle">No recorded workspace activity.</p>}
  </Panel>;
}

export function SettingsPanel({ status, refresh, report, restored, appearance, experience }: Shared & { status: Status; restored: () => void; appearance: ReactNode; experience: ReactNode }) {
  return <Panel title="Settings" description="Manage appearance, memory and backups.">
    {experience}
    {appearance}
    <div className="stack">
      <div className="row"><Brain size={18} /><span><strong>Include pinned memory in prompts</strong><small>Personal pins and pins belonging to the selected project.</small></span>
        <label className="check-label"><input type="checkbox" checked={status.include_pins} onChange={(event) =>
          void api.setPins(event.target.checked).then(refresh).catch(report)} /> Enabled</label>
      </div>
      <div className="row"><Brain size={18} /><span><strong>Retrieve related memories</strong><small>Queries only the session’s own memory scope.</small></span>
        <label className="check-label"><input type="checkbox" checked={status.retrieve_memory} onChange={(event) =>
          void api.setRetrieval(event.target.checked).then(refresh).catch(report)} /> Enabled</label>
      </div>
    </div>
    <BackupSettings restored={restored} report={report} />
  </Panel>;
}

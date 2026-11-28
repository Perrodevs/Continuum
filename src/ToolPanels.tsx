import { useCallback, useEffect, useId, useRef, useState, type FormEvent, type KeyboardEvent } from "react";
import { Blocks, FlaskConical, FolderSearch, X } from "lucide-react";
import { tools, type Integration, type Proposal, type Tool, type ToolHistory, type ToolOutput } from "./toolApi";
import { activeMention, insertMention, mentionedIds } from "./toolMentions";
import TelegramSettings from "./TelegramSettings";

export function ToolComposer({ session, value, onChange, label, placeholder, rows = 2, maxLength, inputRef, onSubmit, enabled = true }:{
  session:number|null;value:string;onChange:(value:string)=>void;label:string;placeholder:string;rows?:number;
  maxLength?:number;inputRef?:React.RefObject<HTMLTextAreaElement|null>;onSubmit?:()=>void;enabled?:boolean;
}) {
  const own = useRef<HTMLTextAreaElement>(null);
  const input = inputRef ?? own;
  const listId = useId();
  const [catalog,setCatalog] = useState<Tool[]>([]);
  const [cursor,setCursor] = useState(0);
  const [open,setOpen] = useState(false);
  const [current,setCurrent] = useState(0);
  const [error,setError] = useState("");
  const mention = enabled && open ? activeMention(value,cursor) : null;
  const matches = mention ? catalog.filter(tool => [tool.label,tool.id,tool.capability,tool.provider_name].some(text => text.toLowerCase().includes(mention.query))).slice(0,8) : [];
  const index = Math.min(current, Math.max(0,matches.length-1));
  useEffect(() => {
    if (!enabled) return;
    let live = true;
    void tools.catalog(session).then(items => { if (live) { setCatalog(items); setError(""); } }).catch(reason => { if (live) setError(String(reason)); });
    return () => { live = false; };
  }, [session,open,enabled]);

  function choose(tool:Tool) {
    const next = insertMention(value,cursor,tool.id);
    if (maxLength !== undefined && next.text.length > maxLength) return;
    onChange(next.text);
    setOpen(false);
    requestAnimationFrame(() => { input.current?.focus(); input.current?.setSelectionRange(next.cursor,next.cursor); });
  }

  function key(event:KeyboardEvent<HTMLTextAreaElement>) {
    if (event.nativeEvent.isComposing) return;
    if (mention && event.key === "Escape") { event.preventDefault(); setOpen(false); return; }
    if (matches.length && ["ArrowDown","ArrowUp","Enter","Tab"].includes(event.key)) {
      event.preventDefault();
      if (event.key === "ArrowDown" || event.key === "ArrowUp") setCurrent((index + (event.key === "ArrowDown" ? 1 : -1) + matches.length) % matches.length);
      else choose(matches[index]);
      return;
    }
    if (onSubmit && event.key === "Enter" && !event.shiftKey) { event.preventDefault(); onSubmit(); }
  }

  const selected = enabled ? mentionedIds(value).flatMap(id => catalog.find(tool => tool.id === id) ?? []) : [];
  return <div className="tool-composer">
    {selected.length > 0 && <div className="inline-actions wrap-actions">{selected.map(tool => <button className="tool-chip" type="button" key={tool.id} aria-label={"Remove " + tool.label}
      onClick={() => onChange(value.replace(/(^|\s)@[^\s]+/g,(match, leading:string) => match.trim() === "@" + tool.id ? leading : match))}>
      {tool.label} <X size={12}/></button>)}</div>}
    <textarea ref={input} aria-label={label} aria-autocomplete={enabled ? "list" : undefined} aria-controls={mention ? listId : undefined}
      aria-activedescendant={matches.length ? listId + "-" + index : undefined}
      required maxLength={maxLength} rows={rows} value={value} placeholder={placeholder} onKeyDown={key}
      onChange={event => { onChange(event.target.value); setCursor(event.target.selectionStart); setOpen(true); setCurrent(0); }}
      onClick={event => { setCursor(event.currentTarget.selectionStart); setOpen(true); }}
      onSelect={event => setCursor(event.currentTarget.selectionStart)} onBlur={() => setOpen(false)} />
    {mention && <div className="mention-menu" role="listbox" aria-label="Available tools" id={listId}>
      {matches.length === 0 ? <p className="subtle">{error || "No matching tools. Connect a server in Plugin Manager or open an approved workspace."}</p> : matches.map((tool,item) =>
        <button type="button" role="option" aria-selected={item === index} id={listId + "-" + item} key={tool.id}
          onMouseDown={event => event.preventDefault()} onClick={() => choose(tool)}>
          {tool.provider === "builtin" ? <FolderSearch size={15}/> : <Blocks size={15}/>}
          <span><strong>{tool.label}</strong><small>{tool.capability} · {tool.permission}</small></span>
        </button>)}
    </div>}
  </div>;
}

function ToolSchema({ session, id }:{session:number|null;id:string}) {
  const [schema,setSchema] = useState<unknown>(null);
  const [error,setError] = useState("");
  return <details onToggle={event => {
    if (event.currentTarget.open) void tools.schema(session,id).then(value => {setSchema(value);setError("");}).catch(reason => setError(String(reason)));
  }}>
    <summary>Input schema</summary>
    {error ? <p className="error-text">{error}</p> : schema ? <pre className="tool-json">{JSON.stringify(schema,null,2)}</pre> : <span className="subtle">Loading…</span>}
  </details>;
}

export function PluginManager() {
  const [integrations,setIntegrations] = useState<Integration[]>([]);
  const [catalog,setCatalog] = useState<Tool[]>([]);
  const [name,setName] = useState("");
  const [endpoint,setEndpoint] = useState("");
  const [busy,setBusy] = useState("");
  const [error,setError] = useState("");
  const [repository,setRepository] = useState("");
  const [transport,setTransport] = useState<"rest" | "mcp">("rest");
  async function update() {
    const [items, available] = await Promise.all([tools.integrations(),tools.catalog(null)]);
    setIntegrations(items);
    setCatalog(available);
  }
  useEffect(() => { void update().catch(reason => setError(String(reason))); },[]);
  async function perform(id:string, action:()=>Promise<unknown>) {
    setBusy(id);
    setError("");
    try { await action(); }
    catch (reason) { setError(String(reason)); }
    finally {
      await update().catch(reason => setError(String(reason)));
      setBusy("");
    }
  }
  function add(event:FormEvent) {
    event.preventDefault();
    void perform("add",async () => { await tools.add(name,endpoint); setName(""); setEndpoint(""); });
  }
  return <section className="panel stack">
    <div><h1>Plugin Manager</h1><p className="subtle">Local MCP tools and connected services</p></div>
    <TelegramSettings />
    {error && <p className="error-text" role="alert">{error}</p>}
    <form className="card stack" onSubmit={add}>
      <h2>Add a local MCP endpoint</h2>
      <div className="field-grid">
        <label>Name<input required value={name} maxLength={60} onChange={event => setName(event.target.value)} /></label>
        <label>Endpoint<input required value={endpoint} maxLength={180} placeholder="http://127.0.0.1:8765/mcp" onChange={event => setEndpoint(event.target.value)} /></label>
      </div>
      <p className="subtle">Use an already-running local server. Connecting discloses Continuum’s client information and requests the tool catalog. Tool calls require a separate review.</p>
      <button className="button self-start" disabled={!!busy}>Save endpoint</button>
    </form>
    {integrations.map(item => <article className="card stack" key={item.id}>
      <div className="inline-actions wrap-actions">{item.endpoint ? <Blocks size={18}/> : <FlaskConical size={18}/>}<h2>{item.name}</h2>
        <span className="plan-label">{busy === item.id ? "Updating…" : item.status}</span></div>
      <p className="subtle">{item.endpoint ?? "Bundled reference · temporary counter and controlled output"}
        {item.protocol && <> · {item.protocol === "REST" ? "GitHub REST" : "MCP " + item.protocol} · {item.tool_count} tools · {item.discovery_ms} ms</>}</p>
      {item.excluded_tools > 0 && <p className="subtle">
        {item.excluded_tools === 1 ? "One advertised tool was excluded" : `${item.excluded_tools} advertised tools were excluded`} because Continuum could not validate their definitions.
      </p>}
      {item.error && <p className="error-text">{item.error}</p>}
      {item.id === "github" ? <div className="stack">
        <p className="subtle">Branches and recent commits for one repository. REST also shows repository metadata. GitHub requires a fine-grained token with Contents: Read.</p>
        {item.resource ? <strong>{item.resource}</strong> : <label>Authorized repository<input value={repository} maxLength={201}
          placeholder="owner/repository" onChange={event => setRepository(event.target.value)} /></label>}
        {!item.resource && <label>GitHub transport<select value={transport} onChange={event => setTransport(event.target.value === "mcp" ? "mcp" : "rest")}>
          <option value="rest">GitHub REST · fixed read operations</option>
          <option value="mcp">Official GitHub MCP · read-only endpoint</option>
        </select></label>}
        <div className="inline-actions wrap-actions">
          <button className="button" disabled={!!busy || !(item.resource || repository.includes("/"))} onClick={() => void perform(item.id,() => tools.linkGitHub(item.resource ?? repository, item.transport ?? transport))}>
            {item.resource ? "Replace token in Keychain" : "Authorize with Keychain"}</button>
          {item.resource && <button className="button" disabled={!!busy} onClick={() => void perform(item.id,() => tools.connect(item.id,"connect"))}>Test and connect</button>}
          {item.status === "connected" && <button className="button" disabled={!!busy} onClick={() => void perform(item.id,() => tools.connect(item.id,"disconnect"))}>Disconnect</button>}
          {item.resource && <button className="button" disabled={!!busy} onClick={() => void perform(item.id,() => tools.connect(item.id,"remove"))}>Revoke local credential</button>}
        </div>
        {item.resource && <p className="subtle">Server-side revocation is available in your GitHub token settings.</p>}
      </div> :       <div className="inline-actions wrap-actions">
        {item.enabled && <button className="button" disabled={!!busy} onClick={() => void perform(item.id,() => tools.connect(item.id,"connect"))}>
          {item.status === "connected" ? "Refresh tools" : "Test and connect"}</button>}
        {item.status === "connected" && <button className="button" disabled={!!busy} onClick={() => void perform(item.id,() => tools.connect(item.id,"disconnect"))}>Disconnect and revoke</button>}
        {item.endpoint && <><button className="button" disabled={!!busy} onClick={() => void perform(item.id,() => tools.connect(item.id,item.enabled ? "disable" : "enable"))}>{item.enabled ? "Disable" : "Enable"}</button>
          <button className="button" disabled={!!busy} onClick={() => void perform(item.id,() => tools.connect(item.id,"remove"))}>Remove configuration</button></>}
      </div>}
      {catalog.filter(tool => tool.provider === item.id).map(tool => <details key={tool.id}>
        <summary>{tool.label} · {tool.effect}</summary><p className="subtle">{tool.description} · {tool.permission}</p>
        <ToolSchema session={null} id={tool.id} />
      </details>)}
    </article>)}
  </section>;
}

export function ToolInspector({ session, revision, objective }:{session:number;revision:number;objective?:string}) {
  const [history,setHistory] = useState<ToolHistory|null>(null);
  const [catalog,setCatalog] = useState<Tool[]>([]);
  const [selected,setSelected] = useState("");
  const [args,setArgs] = useState("{}");
  const [lastProposal,setProposal] = useState<Proposal|null>(null);
  const [result,setResult] = useState<ToolOutput|null>(null);
  const [busy,setBusy] = useState(false);
  const [running,setRunning] = useState(false);
  const [error,setError] = useState("");
  const [open,setOpen] = useState(false);
  const refreshed = useRef(0);
  const inspectorSummary = useRef<HTMLElement>(null);
  const toolSelector = useRef<HTMLSelectElement>(null);
  const approvalHeading = useRef<HTMLElement>(null);
  const reviewHadFocus = useRef(false);
  const refresh = useCallback(async () => {
    const request = ++refreshed.current;
    const [activities,items] = await Promise.all([tools.history(session),tools.catalog(session)]);
    if (request !== refreshed.current) return;
    setHistory(activities);
    setCatalog(items);
  }, [session]);
  useEffect(() => {
    if (open) void refresh().catch(reason => setError(String(reason)));
  }, [refresh,revision,open]);
  const previousActivity = history?.activities.find(item => item.id === lastProposal?.id);
  const settled = previousActivity && !["proposed", "running"].includes(previousActivity.state)
    ? previousActivity : undefined;
  const proposal = settled && !running ? null : lastProposal;
  useEffect(() => {
    if (open && proposal) {
      approvalHeading.current?.focus();
      return;
    }
    // A focused approval control can disappear on rejection, completion or expiry.
    if (open && reviewHadFocus.current && document.activeElement === document.body) {
      (toolSelector.current ?? inspectorSummary.current)?.focus();
    }
    reviewHadFocus.current = false;
  }, [open,proposal]);
  useEffect(() => {
    if (!open || !proposal || running) return;
    const timeout = window.setTimeout(() => {
      void refresh().catch(reason => setError(String(reason)));
    }, proposal.deadline_seconds * 1000);
    return () => window.clearTimeout(timeout);
  }, [open,proposal,running,refresh]);
  async function perform(action:()=>Promise<unknown>) {
    setBusy(true);
    setError("");
    try { await action(); }
    catch (reason) { setError(String(reason)); }
    finally { await refresh().catch(reason => setError(String(reason))); setBusy(false); }
  }

  const available = catalog.filter(tool => tool.capability !== "existing workflow");
  const recommended = history?.selection?.details.tools.find(item => available.some(tool => tool.id === item.id));
  const active = selected ? available.find(tool => tool.id === selected) : available.find(tool => tool.id === recommended?.id);
  function useTool(id:string) {
    setSelected(id);
    setArgs(id === "builtin:list_directory" ? '{"path":"."}' : "{}");
    setResult(null);
  }

  return <details className="task-drawer tool-inspector" onToggle={event => setOpen(event.currentTarget.open)}>
    <summary ref={inspectorSummary}>Tool Inspector</summary>
    {open && <div className="stack drawer-content tool-inspector-content">
      {objective && <p className="subtle">{objective}</p>}
      {error && <p className="error-text" role="alert">{error}</p>}
      {history?.selection && <div className="stack">
        <p className="subtle">{history.selection.intent} · {history.selection.details.method ?? "deterministic"} · {history.selection.selection_us} µs · 0 schemas added to the model context by this selector</p>
        <div className="inline-actions wrap-actions">{history.selection.details.tools.map(tool => <button key={tool.id} type="button" className="button"
          title={tool.reason} disabled={!!proposal || busy || !available.some(item => item.id===tool.id)} onClick={() => useTool(tool.id)}>{tool.label} · {tool.reason}</button>)}</div>
        {history.selection.details.unavailable.length > 0 && <p className="subtle">Unavailable here: {history.selection.details.unavailable.join(", ")}. See Plugin Manager for local MCP connections.</p>}
      </div>}
      {!!history?.selection?.details.candidates?.length && <section className="stack">
        <strong>Catalog candidates</strong>
        {history.selection.details.method === "clarification required" && <p className="subtle">Several tools matched equally. Choose one to review its schema.</p>}
        <div className="inline-actions wrap-actions">{history.selection.details.candidates.map(candidate =>
          <button type="button" className="button" key={candidate.id} disabled={busy || !!proposal || !available.some(tool => tool.id === candidate.id)}
            onClick={() => useTool(candidate.id)}>{candidate.label}</button>)}</div>
      </section>}
      {!!history?.grants.length && <section className="stack">
        <strong>Current session read permissions</strong>
        {history.grants.map(grant => <span className="subtle" key={grant.tool}>{grant.tool} · expires within {grant.remaining_seconds} s</span>)}
        <button type="button" className="button self-start" disabled={busy} onClick={() => void perform(async () => {
          await tools.revoke(session); setProposal(null);
        })}>Revoke session permissions</button>
      </section>}
      {settled && !running && <p className="subtle" role="status">
        {settled.error ?? "This review is closed. Prepare a new review to run the tool."}
      </p>}
      {available.length > 0 && !proposal && <form className="stack" onSubmit={event => {
        event.preventDefault();
        if (!active) return;
        void perform(async () => { setResult(null); setProposal(await tools.propose(session,active.id,selected ? JSON.parse(args) : active.id === "builtin:list_directory" ? {path:"."} : {})); });
      }}>
        <label>Tool<select ref={toolSelector} value={active?.id ?? ""} onChange={event => useTool(event.target.value)}>
          <option value="">Choose a tool</option>{available.map(tool => <option value={tool.id} key={tool.id}>{tool.provider_name} · {tool.label} · {tool.effect}</option>)}
        </select></label>
        {active && <><p className="subtle">{active.description} · {active.permission}</p>
          <ToolSchema key={active.id} session={session} id={active.id} />
          <label>JSON arguments<textarea rows={2} maxLength={4096} value={selected ? args : active.id === "builtin:list_directory" ? '{"path":"."}' : "{}"}
            onChange={event => { setSelected(active.id); setArgs(event.target.value); }} /></label>
          <button className="button self-start" disabled={busy}>Review invocation</button></>}
      </form>}
      {proposal && <section className="card stack" aria-label="Exact tool approval" onFocusCapture={() => {
        reviewHadFocus.current = true;
      }} onBlurCapture={event => {
        if (event.relatedTarget && !event.currentTarget.contains(event.relatedTarget)) reviewHadFocus.current = false;
      }}>
        <strong ref={approvalHeading} tabIndex={-1} role="heading" aria-level={3}>{proposal.tool.provider_name} · {proposal.tool.label} · {proposal.tool.effect}</strong>
        {proposal.resource && <span className="subtle">Repository scope · {proposal.resource}</span>}
        <p className="subtle">{proposal.endpoint ?? proposal.tool.provider} · expires in {proposal.deadline_seconds} s from review · {proposal.schema_tokens_estimate} estimated schema tokens, omitted from the model prompt</p>
        <pre className="tool-json">{JSON.stringify(proposal.arguments,null,2)}</pre>
        <div className="inline-actions wrap-actions">{running
          ? <button className="button" disabled={!proposal.tool.cancellable} onClick={() => void tools.cancel(proposal.id).catch(reason=>setError(String(reason)))}>Request cancel</button>
          : <>{(["once", ...(proposal.session_granted ? ["session"] : proposal.can_grant ? ["grant"] : [])] as const).map(value => {
            const decision = value as "once" | "session" | "grant";
            const labels = {once:"Approve exact call and run",session:"Run with session permission",grant:"Allow this read for 10 min and run"};
            return <button className={decision === "once" ? "button accent" : "button"} key={decision} disabled={busy} onClick={() => void perform(async () => {
              approvalHeading.current?.focus();
              setRunning(true);
              try { setResult(await tools.approve(proposal,decision)); setProposal(null); }
              finally { setRunning(false); }
            })}>{labels[decision]}</button>;
          })}
          <button className="button" disabled={busy} onClick={() => void perform(async () => {
            approvalHeading.current?.focus();
            await tools.deny(proposal.id).finally(() => setProposal(null));
          })}>Deny</button></>}</div>
      </section>}
      {result && <div className="stack" aria-live="polite">
        <strong>{result.status.replaceAll("_"," ")} · {result.duration_ms} ms</strong>
        {result.error && <p className="error-text">{result.error}</p>}
        {result.untrusted_text && <><span className="subtle">Untrusted result{result.truncated ? " · truncated" : ""}</span><pre className="tool-json">{result.untrusted_text}</pre></>}
      </div>}
      {history && history.activities.length > 0 && <details><summary>Recent tool activity</summary>
        {history.activities.map(item => <div className="tool-history" key={item.id}>
          <strong>{item.tool} · {item.state.replaceAll("_"," ")}</strong>
          <span className="subtle">{item.created_at} · {item.argument_bytes} argument bytes · {item.id}
            {item.duration_ms !== null && <> · {item.duration_ms} ms</>}{item.checkpoint !== null && <> · checkpoint #{item.checkpoint}</>}</span>
          {item.error && <small>{item.error}</small>}
        </div>)}
      </details>}
    </div>}
  </details>;
}

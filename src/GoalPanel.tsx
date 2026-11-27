import { describeProgress } from "./personalityPresentation";
import type { Definition } from "./personalityApi";
import { useEffect, useState, type FormEvent } from "react";
import { CirclePause, CirclePlay, GitBranch, Square } from "lucide-react";
import { providers, type AgentRun, type ModelConfig } from "./api";
import { goalControls } from "./goalState";
import { goals, roles, type Goal, type LocalModel, type Resources, type Role, type Limits } from "./intelligenceApi";

const titles: Record<Role, string> = { architect: "Architect", developer: "Developer", tester: "Tester", reviewer: "Reviewer" };
const defaults: Limits = { tasks: 4, steps: 6, requests: 6, corrections: 2, duration_seconds: 600, tokens: 18000 };
const labels: Record<keyof Limits, [string, number, number]> = {
  tasks: ["Maximum planned tasks", 1, 4],
  steps: ["Maximum orchestration steps", 4, 12],
  requests: ["Maximum model requests", 4, 12],
  corrections: ["Maximum retries", 0, 4],
  duration_seconds: ["Goal deadline (seconds)", 60, 3600],
  tokens: ["Total context and output reservation (tokens)", 4096, 96000],
};
const gib = (n: number | null) => n === null ? "unavailable" : (n / 2 ** 30).toFixed(2) + " GiB";
const modelKey = (model: {provider: string; id: string}) => model.provider + "/" + model.id;

export default function GoalPanel({session, config, agentRuns, personality}: {session:number;config:ModelConfig;agentRuns:AgentRun[];personality?:Definition}) {
  const [open,setOpen] = useState(false);
  const [goal,setGoal] = useState<Goal|null>(null);
  const [models,setModels] = useState<LocalModel[]>([]);
  const [unavailable,setUnavailable] = useState<string[]>([]);
  const [resources,setResources] = useState<Resources|null>(null);
  const [error,setError] = useState("");
  const [busy,setBusy] = useState(false);
  const [registryBusy,setRegistryBusy] = useState(false);
  const [objective,setObjective] = useState("");
  const [criteria,setCriteria] = useState("");
  const [files,setFiles] = useState("");
  const [selected,setSelected] = useState("");
  const [assignments,setAssignments] = useState<Partial<Record<Role,string>>>({});
  const [fallback,setFallback] = useState(false);
  const [limits,setLimits] = useState(defaults);
  const [reviewed,setReviewed] = useState(false);
  const [linked,setLinked] = useState("");
  const [requiresVerification,setRequiresVerification] = useState(false);
  const active = goal?.state === "queued" || goal?.state === "running";
  const finished = goal?.state === "completed" || goal?.state === "cancelled";
  const pendingTester = goal?.steps.filter(step=>step.state === "completed").length === 2;
  const controls = goalControls(goal?.state ?? "ready",pendingTester,!!goal?.verification_required,!!goal?.linked_run);
  const localConfig = config.provider === "lm_studio" || config.provider === "ollama";
  const baseModel = models.find(model=>modelKey(model) === selected);
  // Automatic placement reuses the model chosen in Models, or a single already-loaded model.
  const loaded = models.filter(model=>model.loaded);
  const inferredModel = localConfig && config.model ? config : loaded.length === 1
    ? {provider:loaded[0].provider,model:loaded[0].id,context_limit:8192} : null;
  const defaultModel = baseModel ? {provider:baseModel.provider,model:baseModel.id,context_limit:8192} : inferredModel;

  async function refreshRegistry() {
    setRegistryBusy(true);
    try {
      const [inventory,current] = await Promise.all([goals.inventory(),goals.resources()]);
      setModels(inventory.models);
      setUnavailable(inventory.unavailable);
      setResources(current);
    } catch (reason) { setError(String(reason)); }
    finally {setRegistryBusy(false);}
  }

  useEffect(() => {
    if (!open) return;
    void refreshRegistry();
  }, [open]);

  useEffect(() => {
    if (!open) return;
    let live = true;
    let fetching = false;
    async function refresh() {
      if (fetching) return;
      fetching = true;
      try { const value=await goals.latest(session); if (live) setGoal(value); }
      catch (reason) {if (live) setError(String(reason));}
      finally {fetching=false;}
    }
    void refresh();
    const timer=window.setInterval(refresh,active || busy ? 500 : 2000);
    return () => {live=false; window.clearInterval(timer);};
  }, [session,open,active,busy]);

  async function perform(work:()=>Promise<unknown>, waiting = true) {
    if (waiting) setBusy(true);
    setError("");
    try { await work(); setGoal(await goals.latest(session)); }
    catch (reason) { setError(String(reason)); }
    finally { if (waiting) setBusy(false); }
  }

  function create(event:FormEvent) {
    event.preventDefault();
    if (!defaultModel) return;
    const lines = (value:string) => value.split("\n").map(line=>line.trim()).filter(Boolean);
    const roleModels=roles.flatMap(role=>{
      const model=models.find(item=>modelKey(item)===assignments[role]);
      return model ? [{role,model:{provider:model.provider,model:model.id,context_limit:defaultModel.context_limit},fallback}] : [];
    });
    void perform(()=>goals.create(session,{objective,criteria:lines(criteria),files:lines(files),default_model:defaultModel,role_models:roleModels,requires_agent_verification:requiresVerification,limits}));
  }

  return <details className="task-drawer tool-inspector" onToggle={event=>setOpen(event.currentTarget.open)}>
    <summary><span className="inline-actions"><GitBranch size={14}/> Goal Mode {goal && <span className="subtle">· {describeProgress(goal.state, "Goal", personality)}</span>}</span></summary>
    {open && <div className="stack drawer-content tool-inspector-content">
      {error && <p role="alert" className="error-text">{error}</p>}
      <details className="card">
        <summary>Model Registry and resource admission</summary>
        {resources && <p className="subtle">{gib(resources.physical_bytes)} physical · {gib(resources.swap_used_bytes)} swap used · pressure {resources.pressure} · {resources.inference_limit} active inference</p>}
        <button type="button" className="button" disabled={registryBusy} onClick={()=>void refreshRegistry()}>Refresh local providers</button>
        {!!unavailable.length && <p className="subtle">Unavailable providers · {unavailable.join(", ")}</p>}
        <ul>{models.map(model=><li key={modelKey(model)}>
          <strong>{model.id}</strong> · {providers[model.provider]} · {model.loaded ? "loaded" : "installed"}
          <div className="subtle">Advertised context {model.advertised_context ?? "unknown"} · active context {model.loaded_context ?? "unknown"} · loaded allocation {gib(model.loaded_bytes)} · disk {gib(model.model_bytes)}</div>
          <div className="subtle">Native tools {model.tools_advertised === null ? "unknown" : model.tools_advertised ? "advertised" : "not advertised"} · verified JSON handoffs {model.accepted_contracts}
            {model.last_inference_ms !== null && <> · last accepted inference {model.last_inference_ms} ms</>}</div>
        </li>)}</ul>
      </details>
      {(!goal || finished) && <form className="card stack" onSubmit={create}>
        <label>Goal objective<textarea rows={2} value={objective} maxLength={2400} required onChange={event=>setObjective(event.target.value)} /></label>
        <div className="field-grid">
          <label>Acceptance criteria<textarea rows={2} placeholder="One criterion per line" value={criteria} required maxLength={2400} onChange={event=>setCriteria(event.target.value)} /></label>
          <label>Scoped source files<textarea rows={2} placeholder="Up to four workspace-relative paths, one per line" value={files} required maxLength={960} onChange={event=>setFiles(event.target.value)} /></label>
        </div>
        <label>Model selection<select value={selected} onChange={event=>setSelected(event.target.value)}>
          <option value="">Automatic · {inferredModel?.model ?? "choose an available local model"}</option>
          {models.map(model=><option key={modelKey(model)} value={modelKey(model)}>{model.id} · {providers[model.provider]}{model.loaded ? "" : " · load manually"}</option>)}
        </select></label>
        <details><summary>Role assignments and budget</summary><div className="field-grid">
          {roles.map(role=><label key={role}>{titles[role]} model<select value={assignments[role] ?? ""} onChange={event=>setAssignments(prev=>({...prev,[role]:event.target.value}))}>
            <option value="">Same as goal model</option>{models.map(model=><option key={modelKey(model)} value={modelKey(model)}>{model.id} · {providers[model.provider]}</option>)}
          </select></label>)}
          {(Object.keys(labels) as (keyof Limits)[]).map(key=><label key={key}>{labels[key][0]}<input type="number" min={labels[key][1]} max={labels[key][2]} value={limits[key]} required onChange={event=>setLimits(prev=>({...prev,[key]:Number(event.target.value)}))}/></label>)}
        </div><label className="inline-actions"><input type="checkbox" checked={fallback} onChange={event=>setFallback(event.target.checked)} /> Let role assignments fall back to the goal model</label></details>
        <label className="inline-actions"><input type="checkbox" checked={requiresVerification} onChange={event=>setRequiresVerification(event.target.checked)} /> Require an existing Agent run with passing verification</label>
        <button className="button accent self-start" disabled={!defaultModel || busy}>Create bounded goal</button>
      </form>}
      {goal && <div className="card stack">
        <strong>{goal.definition.draft.objective}</strong>
        <ul>{goal.definition.draft.criteria.map((item,index)=><li key={index}>{item}</li>)}</ul>
        <p className="subtle">{describeProgress(goal.state, "Goal", personality)} · {goal.requests}/{goal.definition.draft.limits.requests} model requests · {goal.tokens_reserved.toLocaleString()} reserved tokens
          {goal.checkpoint && <> · checkpoint #{goal.checkpoint}</>}</p>
        {goal.error && <p className="error-text" role="status">{goal.error}</p>}
        <div className="inline-actions wrap-actions">
          {controls.canRun && <button type="button" className="button accent" disabled={busy} onClick={()=>void perform(()=>goals.advance(goal.id))}><CirclePlay size={15}/> Run next role</button>}
          {controls.canPause && <button type="button" className="button" onClick={()=>void perform(()=>goals.control(goal.id,"pause"),false)}><CirclePause size={15}/> Pause</button>}
          {controls.canResume && <button type="button" className="button" disabled={busy} onClick={()=>void perform(()=>goals.control(goal.id,"resume"))}>Resume from checkpoint</button>}
          {controls.canCancel && <button type="button" className="button" onClick={()=>void perform(()=>goals.control(goal.id,"cancel"),false)}><Square size={14}/> Cancel goal</button>}
        </div>
        {goal.state === "ready" && agentRuns.length>0 && !goal.steps.some(step=>step.role==="tester" || step.role==="reviewer") && <div className="inline-actions wrap-actions">
          <select aria-label="Existing Agent verification run" value={linked} onChange={event=>setLinked(event.target.value)}>
            <option value="">Choose an Agent run for verification</option>{agentRuns.map(run=><option key={run.id} value={run.id}>#{run.id} · {run.objective.slice(0,68)}</option>)}
          </select>
          <button type="button" className="button" disabled={!linked || busy} onClick={()=>void perform(()=>goals.link(goal.id,Number(linked)))}>Attach review evidence</button>
        </div>}
        {goal.verification_required && !goal.linked_run && <p className="subtle">Attach verified Agent evidence before Tester can start.</p>}
        {goal.linked_run && <p className="subtle">Linked Agent run #{goal.linked_run}</p>}
        <div className="goal-roles">{roles.map((role,index)=>{
          const attempts=goal.steps.filter(step=>step.role===role);
          const step=attempts.at(-1);
          return <details className="card" key={role}>
            <summary>{titles[role]} · {step?.state ?? "pending"}</summary>
            {index>0 && <span className="subtle">Depends on {titles[roles[index-1]]}</span>}
            {attempts.map(attempt=><div className="stack" key={attempt.id}>
              <span className="subtle">#{attempt.id} · {attempt.state} · receipt {attempt.receipt}</span>
              {attempt.details && <div className="subtle">
                {attempt.details.route.config.model} · {attempt.details.route.reason}<br/>
                {attempt.details.route.capability && <>Tier {attempt.details.route.capability.tier} · minimum {attempt.details.route.capability.minimum_context} context · {attempt.details.route.capability.observed_contracts} prior structured handoffs<br/></>}
                Context {attempt.details.context.estimated_input}/{attempt.details.context.window} estimated · {attempt.details.input_reported ?? "—"} provider input · {attempt.details.output_reported ?? "—"} provider output<br/>
                Queue {attempt.details.queue_ms} ms · context {attempt.details.context_assembly_us == null ? "—" : (attempt.details.context_assembly_us / 1000).toFixed(2)} ms · first content {attempt.details.first_content_ms ?? "—"} ms · inference {attempt.details.inference_ms ?? "—"} ms · pressure {attempt.details.resources.pressure}
              </div>}
              {attempt.error && <p className="error-text">{attempt.error}</p>}
              {attempt.handoff && <><p>{attempt.handoff.summary}</p><ul>{(attempt.handoff.plan ?? attempt.handoff.change_proposals ?? attempt.handoff.verification_steps ?? attempt.handoff.findings ?? []).map((item,index)=><li key={index}>{item}</li>)}</ul>
                {attempt.handoff.recommendation && <span className="subtle">Reviewer recommendation · {attempt.handoff.recommendation.replaceAll("_"," ")}</span>}</>}
            </div>)}
          </details>;
        })}</div>
        {controls.canVerify && <>
          <label className="inline-actions"><input type="checkbox" checked={reviewed} onChange={event=>setReviewed(event.target.checked)} /> I independently checked the acceptance criteria.</label>
          <button type="button" className="button accent self-start" disabled={!reviewed || busy} onClick={()=>void perform(async()=>{await goals.finalize(goal.id,true);setReviewed(false);})}>Submit verification</button>
        </>}
        <details><summary>Bound source evidence</summary>{goal.definition.sources.map(source=><p key={source.path} className="tool-history"><strong>{source.path}</strong><span>{source.hash}</span></p>)}</details>
      </div>}
    </div>}
  </details>;
}

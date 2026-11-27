import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState, type FormEvent } from "react";
import { goals, type LocalModel, type Resources } from "./intelligenceApi";

type Route = { intent: string; tier: number; reason: string };
type Row = { variant: string; tasks: number; first: number; final: number };
type Snapshot = {
  qualification: { suite: string; status: string; qualified: number; total: number };
  routing: { profile: string; correct: number; total: number };
  evidence: {
    status: string; multi_agent_ready: boolean; readiness_reason?: string;
    coding?: { model: string; baseline: Row[]; repeat: Row[]; holdout_status: string; failures?: Record<string, number> };
    routing_model?: { model: string; correct: number; total: number; valid: number };
    comparison_status?: string;
  };
};

export default function IntelligenceInspector() {
  const [data, setData] = useState<Snapshot>();
  const [models, setModels] = useState<LocalModel[]>([]);
  const [resources, setResources] = useState<Resources>();
  const [request, setRequest] = useState("");
  const [route, setRoute] = useState<Route>();
  const [error, setError] = useState("");
  useEffect(() => {
    let alive = true;
    const load = async () => {
      const results = await Promise.allSettled([
        invoke<Snapshot>("intelligence_evaluation"),
        goals.inventory(),
        goals.resources(),
      ]);
      if (!alive) return;
      const [evaluation, inventory, system] = results;
      if (evaluation.status === "fulfilled") setData(evaluation.value);
      else setError(String(evaluation.reason));
      if (inventory.status === "fulfilled") setModels(inventory.value.models);
      if (system.status === "fulfilled") setResources(system.value);
    };
    void load();
    const refresh = window.setInterval(() => void load(), 15000);
    return () => { alive = false; window.clearInterval(refresh); };
  }, []);
  async function preview(event: FormEvent) {
    event.preventDefault();
    setError("");
    setRoute(undefined);
    try { setRoute(await invoke<Route>("intelligence_route_preview", { request })); }
    catch (reason) { setError(String(reason)); }
  }
  const coding = data?.evidence.coding;
  const lightweight = data?.evidence.routing_model;
  return <section className="benchmark-empty">
    <h2>Intelligence Inspector</h2>
    {error && <p role="alert">{error}</p>}
    <p>{data ? `${data.qualification.suite} · ${data.qualification.qualified}/${data.qualification.total} reserved evaluators qualified` : "Reading qualification evidence…"}</p>
    <p>{resources ? `Memory pressure ${resources.pressure} · ${resources.inference_limit} active inference slot` : "Resource status unavailable"}</p>
    {data && <>
      <p>Multi-agent coding · {data.evidence.multi_agent_ready ? "Ready for supervised review" : "Disabled"}{data.evidence.readiness_reason && ` · ${data.evidence.readiness_reason}`}</p>
      <p>Routing profile {data.routing.profile} · rules {data.routing.correct}/{data.routing.total} exact
        {lightweight && ` · ${lightweight.model} ${lightweight.correct}/${lightweight.total} exact, ${lightweight.valid} valid responses`}</p>
    </>}
    {coding && <details>
      <summary>Coding profile and comparison</summary>
      <p>{coding.model} · {data?.evidence.comparison_status} · reserved evaluation {coding.holdout_status}</p>
      <div className="benchmark-table"><table>
        <thead><tr><th>Run</th><th>Method</th><th>First verified</th><th>Final verified</th></tr></thead>
        <tbody>{[{ name: "Baseline", rows: coding.baseline }, { name: "Repeat", rows: coding.repeat }].flatMap(({name, rows}) =>
          rows.map((row) => <tr key={`${name}-${row.variant}`}><th>{name}</th>
            <td>{row.variant.replaceAll("_", " ")}</td><td>{row.first}/{row.tasks}</td><td>{row.final}/{row.tasks}</td></tr>))}</tbody>
      </table></div>
      {coding.failures && <ul>{Object.entries(coding.failures).map(([kind, count]) =>
        <li key={kind}>{kind.replaceAll("_", " ")} · {count}</li>)}</ul>}
    </details>}
    <details><summary>Local language model inventory</summary>
      {models.length === 0 && <p>No local language models reported.</p>}
      {models.map((model) => <p key={`${model.provider}-${model.id}`}>
        {model.id} · {model.loaded ? "loaded" : "installed"} · {model.format ?? "format unavailable"} · {model.quantization ?? "quantization unavailable"}
        {model.loaded_context != null && ` · ${model.loaded_context.toLocaleString()} loaded context`}
      </p>)}
    </details>
    <form onSubmit={preview} className="benchmark-controls">
      <label>Route preview <input value={request} maxLength={3500} onChange={(event) => setRequest(event.target.value)} /></label>
      <button disabled={!request.trim()}>Classify</button>
    </form>
    {route && <p role="status">Tier {route.tier} · {route.intent.replaceAll("_", " ")} · {route.reason}</p>}
  </section>;
}

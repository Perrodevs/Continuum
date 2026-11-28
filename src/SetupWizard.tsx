import { Check, ChevronLeft, ChevronRight, X } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { api, providers, type ModelConfig, type Provider } from "./api";
import mark from "./mark.svg";
import type { SetupInventory, SetupModel, SetupProvider } from "./setupApi";
import { modelSelection, setupStep, steps } from "./setupWizardFlow";
import { voiceModeAvailable } from "./featureAvailability";
import "./setupWizard.css";

type Props = {
  config: ModelConfig;
  progress: { step: number; completed: boolean };
  initialStep?: number;
  saveProgress: (step: number, completed: boolean) => Promise<void>;
  saveModel: (config: ModelConfig) => Promise<void>;
  discover: () => Promise<SetupInventory>;
  close: () => void;
  openDependencies: () => void;
};

const healthLabels: Record<SetupModel["recommendation"], string> = {
  comfortable: "Comfortable at the estimated load",
  constrained: "Possible with limited headroom",
  not_recommended: "Not recommended on this Mac",
  unknown: "Memory fit unknown",
};

function providerStatus(found: SetupProvider) {
  if (found.server === "reachable") {
    return found.installed === true ? "App detected · server reachable" : "Server reachable · local app installation unconfirmed";
  }
  if (found.installed === true) return "App detected · start its local server";
  return found.installed === false ? "App not detected · server not reachable" : "Installation unconfirmed · server not reachable";
}

function capacity(model: SetupModel) {
  const values = [model.advertised_context, model.loaded_context].filter((value): value is number => value !== null);
  return values.length ? Math.min(...values) : null;
}

export default function SetupWizard({ config, progress, initialStep, saveProgress, saveModel, discover, close, openDependencies }: Props) {
  const [step, setStep] = useState(() => setupStep(initialStep ?? (progress.completed ? 0 : progress.step)));
  const [finished, setFinished] = useState(false);
  const [provider, setProvider] = useState<Provider>(config.provider);
  const [model, setModel] = useState(config.model);
  const [inventory, setInventory] = useState<SetupInventory>();
  const [scanning, setScanning] = useState(false);
  const [scanFailed, setScanFailed] = useState(false);
  const [memory, setMemory] = useState<boolean>();
  const [memoryDraft, setMemoryDraft] = useState(false);
  const [memoryCheck, setMemoryCheck] = useState(0);
  const [memoryFailed, setMemoryFailed] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [message, setMessage] = useState("");
  const heading = useRef<HTMLHeadingElement>(null);
  const checked = useRef(false);
  const scanInProgress = useRef(false);

  useEffect(() => { heading.current?.focus(); }, [step, finished]);

  const scan = useCallback(async () => {
    if (scanInProgress.current) return;
    scanInProgress.current = true;
    setScanning(true);
    setScanFailed(false);
    try {
      setInventory(await discover());
    } catch {
      setInventory(undefined);
      setScanFailed(true);
    } finally {
      scanInProgress.current = false;
      setScanning(false);
    }
  }, [discover]);

  useEffect(() => {
    if (step !== 1 || checked.current) return;
    checked.current = true;
    void scan();
  }, [step, scan]);

  useEffect(() => {
    if (step !== 2) return;
    let live = true;
    setMemoryFailed(false);
    void api.automaticMemory().then((enabled) => {
      if (!live) return;
      setMemory(enabled);
      setMemoryDraft(enabled);
    }).catch(() => { if (live) setMemoryFailed(true); });
    return () => { live = false; };
  }, [step, memoryCheck]);

  const found = inventory?.providers.find((candidate) => candidate.id === provider);
  const selected = found?.models.find((candidate) => (candidate.runtime_id ?? candidate.id) === model);
  const selectedTooSmall = selected !== undefined && (capacity(selected) ?? 1024) < 1024;
  const canUseSelected = found?.server === "reachable" && selected !== undefined && !selectedTooSmall && !scanning;

  async function perform(work: () => Promise<void>, fallback: string) {
    if (busy) return;
    setBusy(true);
    setError("");
    setMessage("");
    try { await work(); }
    catch { setError(fallback); }
    finally { setBusy(false); }
  }

  async function advance(next: number, complete = false) {
    if (!progress.completed || complete) await saveProgress(next, complete);
    setStep(next);
    if (complete) setFinished(true);
  }

  function move(next: number) {
    void perform(() => advance(next), "Setup progress could not be saved. Try again before closing this window.");
  }

  function useModel() {
    if (!selected || !canUseSelected) return;
    void perform(async () => {
      let limit = capacity(selected);
      const modelId = selected.runtime_id ?? selected.id;
      if (provider === "ollama") {
        try {
          const metadata = await api.metadata(modelSelection(config, provider, modelId, limit));
          if (metadata.maximum !== null) limit = limit === null ? metadata.maximum : Math.min(limit, metadata.maximum);
        } catch (failure) {
          setError(String(failure).includes("does not advertise text completion")
            ? "This Ollama model does not report support for text replies. Choose a chat model."
            : "Continuum couldn’t verify this Ollama model. Check that it’s still installed and try again.");
          return;
        }
      }
      if (limit !== null && limit < 1024) {
        setError("This model reports a context smaller than Continuum supports.");
        return;
      }
      const next = modelSelection(config, provider, modelId, limit);
      if (next !== config) await saveModel(next);
      await advance(2);
    }, "The model selection or setup progress could not be saved. Check the local connection and try again.");
  }

  function saveMemory() {
    void perform(async () => {
      await api.setAutomaticMemory(memoryDraft);
      setMemory(memoryDraft);
      setMessage("Memory preference saved.");
    }, "The memory preference could not be saved. Try again or leave this step for later.");
  }

  const title = finished ? "Setup complete" : [
    "Welcome to Continuum",
    "Choose a local model",
    "Choose what to remember",
    "Review your setup",
  ][step];

  return <section className="panel setup-wizard" aria-labelledby="setup-wizard-heading">
    <div className="setup-wizard-shell">
      <div className="setup-wizard-header">
        <img src={mark} alt="" />
        {!finished && <button type="button" className="button" disabled={busy} onClick={close}>
          <X size={14} aria-hidden="true" /> Finish later
        </button>}
      </div>
      {!finished && <ol className="setup-wizard-steps" aria-label="Setup steps">
        {steps.map((label, index) => <li key={label} data-reached={index <= step || undefined}
          aria-current={index === step ? "step" : undefined}>{label}</li>)}
      </ol>}
      <div className="setup-wizard-body" aria-busy={busy}>
        <h1 id="setup-wizard-heading" ref={heading} tabIndex={-1}>{title}</h1>
        {error && <p className="error-text" role="alert">{error}</p>}
        {message && <p className="success" role="status">{message}</p>}
        {finished ? <>
          <p>{config.model ? "Open Chat and write your first message." : "You can open Chat now and choose a model when you’re ready for AI replies."}</p>
          <p className="subtle">You can revisit setup from Settings.</p>
        </> : step === 0 ? <>
          <p>Continuum is an AI workspace for your Mac. It connects to a local AI model for replies and saves your conversations on this computer.</p>
          <dl className="setup-wizard-readout">
            <dt>Chat</dt><dd>Ask a question, draft a message, or work through an idea.</dd>
            <dt>Memory Core</dt><dd>Review the facts and preferences Continuum can remember across chats.</dd>
            <dt>Agent</dt><dd>In Advanced mode, add a project folder, plan work and review proposed operations.</dd>
          </dl>
        </> : step === 1 ? <>
          <p>LM Studio and Ollama run AI models on your Mac. Choose the app you use, start its local server, then select the model you want Continuum to use for replies.</p>
          <div className="card stack">
            <label>Local model app (provider)
              <select value={provider} onChange={(event) => {
                const next = event.target.value as Provider;
                setProvider(next);
                setModel(next === config.provider ? config.model : "");
              }}>
                <option value="lm_studio">{providers.lm_studio}</option>
                <option value="ollama">{providers.ollama}</option>
                {config.provider === "compatible" && <option value="compatible">Saved compatible connection</option>}
              </select>
            </label>
            <div className="setup-wizard-options">
              <button type="button" className="button" onClick={() => void scan()} disabled={busy || scanning}>
                {scanning ? "Looking for models…" : "Check for models"}
              </button>
              {scanning && <span className="subtle" role="status">Looking for installed apps and models.</span>}
            </div>
            {scanFailed && <p className="error-text" role="alert">Continuum could not check local providers. Try again or continue without a model.</p>}
            {provider === "compatible" && <p className="subtle">Your saved connection is kept. Manage the endpoint in Models in Advanced mode.</p>}
            {found && <p className="subtle" role="status">{providerStatus(found)}</p>}
            {found?.server === "reachable" && <label>Model
              <select value={model} onChange={(event) => setModel(event.target.value)}>
                <option value="">Choose a discovered model</option>
                {model && !selected && <option value={model}>{model} (saved)</option>}
                {found.models.map((entry) => <option key={entry.id} value={entry.runtime_id ?? entry.id}>
                  {entry.id}{entry.loaded === true ? " (loaded)" : ""}
                </option>)}
              </select>
            </label>}
            {found?.server === "reachable" && found.models.length === 0 && <p className="subtle">
              {found.model_list_complete ? "The server reports no models. Add a model in your provider app." : "This server did not provide a complete model list. Check its model screen."}
            </p>}
            {found && <details>
              <summary>Help with {providers[provider]}</summary>
              <p className="subtle">{provider === "lm_studio"
                ? "In LM Studio, download a chat model and start the local server from its Developer tab."
                : provider === "ollama" ? "Start Ollama and add a model that supports chat."
                  : "Start the app serving your saved local endpoint and make sure it lists a chat model."} Review the download size and license in your provider, then check for models here.</p>
              <p className="path">{found.management_url}</p>
              <button type="button" className="button" onClick={() => void perform(async () => {
                await navigator.clipboard.writeText(found.management_url);
                setMessage("Provider guide address copied.");
              }, "Copy the displayed address manually.")}>Copy guide address</button>
            </details>}
            {selected && <dl className="setup-wizard-readout subtle">
              <dt>{healthLabels[selected.recommendation]}</dt><dd>{selected.explanation}</dd>
              <dt>Context</dt>
              <dd>{capacity(selected)?.toLocaleString() ?? "Unknown"}{capacity(selected) !== null ? " tokens reported" : ""}</dd>
              <dt>Loaded in memory</dt>
              <dd>{selected.loaded ? "Yes" : found?.loaded_list_complete ? "No. Your provider may require you to open the model first." : "Unknown"}</dd>
              {selected.estimated_bytes !== null && <><dt>Estimated memory</dt><dd>{(selected.estimated_bytes / 1_073_741_824).toFixed(1)} GiB</dd></>}
              {selected.model_bytes !== null && <><dt>Model files</dt><dd>{(selected.model_bytes / 1_073_741_824).toFixed(1)} GiB{selected.quantization ? ` · ${selected.quantization}` : ""}</dd></>}
              {selected.recommended_context !== null && <><dt>Suggested starting context</dt><dd>{selected.recommended_context.toLocaleString()} tokens</dd></>}
            </dl>}
            {selectedTooSmall && <p className="error-text">This model reports a context smaller than Continuum supports. Choose a different model.</p>}
          </div>
          <p className="subtle">Selecting a model saves your choice. Downloads and installation are managed separately.</p>
        </> : step === 2 ? <>
          <p>Choose whether Continuum should automatically save useful facts and preferences across conversations.</p>
          <div className="card stack">
            <strong>Automatic memory</strong>
            <p className="subtle">Let Continuum keep useful facts over time. You can inspect, edit, or delete saved records in Memory Core. Asking Continuum to remember something still works with this setting off.</p>
            {memoryFailed ? <>
              <p className="error-text" role="alert">The memory preference could not be read.</p>
              <button type="button" className="button self-start" onClick={() => setMemoryCheck((value) => value + 1)}>Retry memory check</button>
            </> : memory === undefined ? <p className="subtle" role="status">Checking your preference…</p> : <>
              <label className="check-label"><input type="checkbox" checked={memoryDraft} disabled={busy}
                onChange={(event) => { setMemoryDraft(event.target.checked); setMessage(""); }} /> Save lasting facts and preferences automatically</label>
              <button type="button" className="button self-start" disabled={busy || memory === memoryDraft} onClick={saveMemory}>Save memory preference</button>
            </>}
          </div>
          {voiceModeAvailable && <div className="card stack">
            <strong>Voice and optional components</strong>
            <p className="subtle">System Health shows what is ready, what needs a download, and the exact approval required for each action.</p>
            <button type="button" className="button self-start" disabled={busy} onClick={openDependencies}>Review optional components</button>
          </div>}
        </> : <>
          <dl className="card setup-wizard-readout">
            <dt>Chat model</dt><dd>{config.model ? `${config.model} · ${providers[config.provider]}` : "Choose one later in Chat."}</dd>
            <dt>Saved memory</dt><dd>Review and control what Continuum remembers in Memory Core.</dd>
            {voiceModeAvailable && <><dt>Voice</dt><dd>Review dictation and spoken reply preferences in Voice Settings.</dd></>}
          </dl>
          <p className="subtle">To add a project folder or use Agent, switch to Advanced in Settings.</p>
        </>}
      </div>
      <div className="setup-wizard-footer">
        {!finished && step > 0 ? <button type="button" className="button" disabled={busy} onClick={() => move(step - 1)}>
          <ChevronLeft size={15} aria-hidden="true" /> Back
        </button> : <span />}
        <div className="setup-wizard-options">
          {finished ? <button type="button" className="button accent" onClick={close}>Open Chat</button> :
            step === 0 ? <button type="button" className="button accent" disabled={busy} onClick={() => move(1)}>
              Continue <ChevronRight size={15} aria-hidden="true" />
            </button> : step === 1 ? <>
              <button type="button" className="button" disabled={busy} onClick={() => move(2)}>Choose model later</button>
              <button type="button" className="button accent" disabled={busy || !canUseSelected} onClick={useModel}>
                Use this model <ChevronRight size={15} aria-hidden="true" />
              </button>
            </> : step === 2 ? <button type="button" className="button accent" disabled={busy} onClick={() => move(3)}>
              Continue <ChevronRight size={15} aria-hidden="true" />
            </button> : <button type="button" className="button accent" disabled={busy} onClick={() => void perform(
              () => advance(3, true), "Setup completion could not be saved. Try again before closing this window.",
            )}><Check size={15} aria-hidden="true" /> Finish setup</button>}
        </div>
      </div>
    </div>
  </section>;
}

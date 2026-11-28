import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { Activity, AudioLines, Box, Brain, CircleHelp, Cpu, Database, Plug, RefreshCw, Server } from "lucide-react";
import { getVersion } from "@tauri-apps/api/app";
import { api, providers, type ModelConfig, type RuntimeStatus } from "./api";
import { goals } from "./intelligenceApi";
import { storageLabel } from "./integrityView";
import type { SetupInventory, SetupProvider } from "./setupApi";
import { modelReading, storageReading, type Reading } from "./setupHealthView";
import { tools } from "./toolApi";
import { voiceApi } from "./voiceApi";
import { voiceModeAvailable } from "./featureAvailability";
import "./setupHealth.css";

type Props = {
  advanced: boolean;
  config: ModelConfig;
  inventory?: SetupInventory | null;
  inspectingProviders?: boolean;
  inventoryFailed?: boolean;
  inspectProviders: () => void | Promise<SetupInventory>;
  configuredConnection?: "unchecked" | "checking" | "online" | "offline";
  configuredModelAvailable?: boolean;
  providerCheckedAt: number | null;
  openSettings: () => void;
  openSetup: () => void;
  openVoice?: () => void;
  openMemory: () => void;
  openTools: () => void;
  advancedDetails?: ReactNode;
  children?: ReactNode;
};

async function readLocal(advanced: boolean) {
  const [version, storage, integrity, status, automatic, embedding, voice, audio, pressure, integrations] =
    await Promise.allSettled([
      getVersion(), api.storageState(), api.lastIntegrity(), api.status(), api.automaticMemory(), api.embeddingModel(),
      voiceModeAvailable ? voiceApi.settings() : undefined, voiceModeAvailable ? voiceApi.inventory() : undefined,
      goals.resources(), advanced ? tools.integrations() : undefined,
    ]);
  return {
    version: fulfilled(version), storage: fulfilled(storage), integrity: fulfilled(integrity),
    status: fulfilled(status), automatic: fulfilled(automatic), embedding: fulfilled(embedding),
    voice: fulfilled(voice), audio: fulfilled(audio), pressure: fulfilled(pressure), integrations: fulfilled(integrations),
  };
}

type Local = Awaited<ReturnType<typeof readLocal>>;
type LocalAction = { label: string; run: () => void; busy?: boolean };

function fulfilled<T>(result: PromiseSettledResult<T>): T | undefined {
  return result.status === "fulfilled" ? result.value : undefined;
}

function inboxBytes(bytes?: number | null) {
  return bytes == null ? "Unknown" : `${(bytes / 2 ** 30).toFixed(1)} GiB`;
}

function providerNote(provider: SetupProvider): Reading {
  const app = provider.installed === true ? "Installation detected"
    : provider.installed === false ? "Installation not detected" : "Installation not checked";
  if (provider.server === "unreachable") {
    return { status: "action", label: "Server offline", detail: `${app}. Start the provider’s local server and check again.` };
  }
  const count = provider.models.length;
  const total = provider.model_list_complete ? `${count} model${count === 1 ? "" : "s"} listed`
    : count ? `${count} reported; complete list unavailable` : "Model list unavailable";
  return { status: "ready", label: "Server connected", detail: `${app}. ${total}.` };
}

const unknown: Reading = { status: "unknown", label: "Status unavailable", detail: "Refresh health to try this check again." };

function HealthRow({ title, icon: Icon, reading, action, announce, children }: {
  title: string; icon: typeof Activity; reading: Reading; action?: LocalAction; announce?: boolean; children?: ReactNode;
}) {
  return <li className="setup-health-row">
    <Icon className="setup-health-icon" size={18} aria-hidden="true" focusable="false" />
    <div className="setup-health-copy">
      <h2>{title}</h2>
      <span className={`setup-health-pill ${reading.status}`} role={announce ? "status" : undefined}>{reading.label}</span>
      <p>{reading.detail}</p>
      {children}
    </div>
    {action && <button type="button" className="button" onClick={action.run} aria-disabled={action.busy || undefined}>
      {action.label}
    </button>}
  </li>;
}

export default function SetupHealth({
  advanced, config, inventory, inspectingProviders, inventoryFailed, inspectProviders, configuredConnection,
  configuredModelAvailable, providerCheckedAt, openSettings, openSetup, openVoice, openMemory, openTools, advancedDetails, children,
}: Props) {
  const [local, setLocal] = useState<Local>();
  const [loading, setLoading] = useState(true);
  const [updated, setUpdated] = useState<Date>();
  const [runtime, setRuntime] = useState<RuntimeStatus>();
  const [checkingRuntime, setCheckingRuntime] = useState(false);
  const [runtimeFailed, setRuntimeFailed] = useState(false);
  const [showTechnicalDetails, setShowTechnicalDetails] = useState(false);
  const heading = useRef<HTMLHeadingElement>(null);
  const localRequest = useRef(0);
  const runtimeRequest = useRef(0);

  const refresh = useCallback(() => {
    const request = ++localRequest.current;
    setLoading(true);
    void readLocal(advanced).then((result) => {
      if (localRequest.current === request) {
        setLocal(result);
        setUpdated(new Date());
        setLoading(false);
      }
    });
  }, [advanced]);

  useEffect(() => {
    heading.current?.focus();
    refresh();
    return () => { ++localRequest.current; ++runtimeRequest.current; };
  }, [refresh]);

  async function checkRuntime() {
    if (checkingRuntime) return;
    const request = ++runtimeRequest.current;
    setCheckingRuntime(true);
    setRuntimeFailed(false);
    try {
      const result = await api.runtimeStatus();
      if (runtimeRequest.current === request) setRuntime(result);
    } catch {
      if (runtimeRequest.current === request) {
        setRuntime(undefined);
        setRuntimeFailed(true);
      }
    } finally {
      if (runtimeRequest.current === request) setCheckingRuntime(false);
    }
  }

  const configuredEndpoint = config.provider === "compatible" || !!config.endpoint?.trim();
  const provider = configuredEndpoint || configuredConnection !== "online" ? undefined
    : inventory?.providers.find(({ id, server }) => id === config.provider && server === "reachable");
  const providerStatus: Reading = configuredConnection === "online"
      ? { status: "ready", label: "Server connected", detail: "The configured provider answered the model-list request." }
    : configuredConnection === "offline"
      ? { status: "action", label: "Server offline", detail: "Start your local provider or review its connection in setup." }
    : { status: "unknown", label: inspectingProviders || configuredConnection === "checking" ? "Checking providers…" : "Provider not checked",
        detail: inventoryFailed ? "Continuum could not run provider discovery. Try again."
          : "Check whether your local model provider is running." };

  const model = provider?.models.find(({ id, runtime_id }) => id === config.model || runtime_id === config.model);
  const modelStatus = modelReading(config.model, configuredModelAvailable === false ? undefined : provider, configuredModelAvailable);
  const memoryStatus: Reading = local?.automatic === undefined || local.status === undefined
    ? unknown
    : {
        status: "ready", label: local.automatic ? "Automatic memory on" : "Explicit memory available",
        detail: `${local.status.memory_count} saved ${local.status.memory_count === 1 ? "memory" : "memories"}. Review or forget saved facts in Memory.`,
      };
  const audio = local?.audio;
  const voiceStatus: Reading = local?.voice === undefined ? unknown
    : !local.voice.enabled ? { status: "unknown", label: "Optional · off", detail: "Enable Voice in Voice Settings if you want to dictate or hear replies." }
    : audio?.permission === "unavailable" || !audio ? unknown
    : !audio.devices.length ? { status: "action", label: "No microphone detected", detail: "Check your input device in Voice Settings." }
    : audio.recognition === "runtime_missing"
      ? { status: "action", label: "Recognition setup needed", detail: "Dictation needs the optional local speech recognizer. Playback uses a separate local voice." }
    : audio.recognition === "model_missing"
      ? { status: "action", label: "Speech model missing", detail: "Review the optional Whisper model below before downloading." }
    : audio.permission === "denied" || audio.permission === "restricted"
      ? { status: "blocked", label: "Microphone access unavailable", detail: "Review the microphone permission for Continuum in System Settings." }
    : {
        status: audio.permission === "authorized" ? "ready" : "action",
        label: audio.permission === "authorized" ? "Microphone allowed" : "Microphone permission pending",
        detail: "The recognition model was found. Continuum verifies it before recording and requests access when you start.",
      };

  const runtimeStatus: Reading = checkingRuntime
    ? { status: "unknown", label: "Checking Sandbox…", detail: "Continuum is checking local execution assets without starting a guest." }
    : runtime?.active
      ? { status: "ready", label: "Guest active", detail: "An approved operation is running in the offline Sandbox." }
    : runtime?.available
      ? { status: "ready", label: "Artifacts verified", detail: "Each guest still needs an isolation check before an approved operation runs." }
    : runtime
      ? { status: "action", label: "Setup required", detail: runtime.detail }
    : runtimeFailed ? unknown
    : { status: "unknown", label: "Sandbox not checked", detail: "The optional Sandbox isolates development commands from your Mac." };

  const mcp = local?.integrations?.filter(({ transport }) => transport !== "rest");
  const connected = mcp?.filter(({ status, enabled }) => enabled && status === "connected").length ?? 0;
  const failed = mcp?.some(({ enabled, status }) => enabled && ["authentication required", "expired or revoked", "error"].includes(status));
  const mcpStatus: Reading = mcp === undefined ? unknown
    : !mcp.length ? { status: "unknown", label: "No MCP integrations", detail: "You can add optional tools in Advanced Mode." }
    : failed ? { status: "action", label: "Review connections", detail: `${connected} of ${mcp.length} connected. Review failed or expired connections in Plugin Manager.` }
    : connected ? { status: "ready", label: `${connected} connected`, detail: `${mcp.length} configured. Tool permissions still apply.` }
    : { status: "unknown", label: "No active connections", detail: "Connect an enabled integration in Plugin Manager when you need it." };

  const resource = local?.pressure ?? inventory?.hardware;
  const pressureStatus: Reading = resource?.pressure === "normal"
    ? { status: "ready", label: "Memory pressure normal", detail: "Continuum checks resource availability before starting supported local operations." }
    : resource?.pressure === "critical" || resource?.pressure === "warning"
      ? { status: "blocked", label: resource.pressure === "critical" ? "Critical memory pressure" : "Elevated memory pressure",
          detail: "Some local features pause to protect your Mac. Try again after memory pressure returns to normal." }
    : { status: "unknown", label: "Memory pressure unknown", detail: "This system did not provide a pressure reading." };

  return <section className="panel setup-health" aria-labelledby="setup-health-title">
    <header className="setup-health-header">
      <div>
        <h1 id="setup-health-title" ref={heading} tabIndex={-1}>System Health</h1>
        <p>See what’s ready on this Mac and what needs attention{local?.version ? ` · Continuum ${local.version}` : ""}.</p>
      </div>
      <button type="button" className="button" aria-disabled={loading || undefined} onClick={() => { if (!loading) refresh(); }}>
        <RefreshCw size={14} aria-hidden="true" /> {loading ? "Refreshing…" : "Refresh local status"}
      </button>
    </header>
    <p className="setup-health-updated" role="status">
      {loading ? "Reading local status." : updated ? `Last checked ${updated.toLocaleTimeString()}` : ""}
    </p>
    <ul className="setup-health-list" aria-label="System checks" aria-busy={loading || undefined}>
      <HealthRow title={providers[config.provider]} icon={Server} reading={providerStatus} announce
        action={{ label: inspectingProviders ? "Checking providers…" : "Check providers", busy: inspectingProviders,
          run: () => { if (!inspectingProviders) void Promise.resolve(inspectProviders()).catch(() => {}); } }}>
        {providerCheckedAt !== null && <p className="setup-health-detail">Provider last checked {new Date(providerCheckedAt).toLocaleTimeString()}</p>}
        {advanced && inventory && <ul className="setup-health-evidence">
          {inventory.providers.map((item) => <li key={item.id}><strong>{providers[item.id]}</strong> {providerNote(item).detail}</li>)}
        </ul>}
      </HealthRow>
      <HealthRow title="Chat model" icon={Cpu} reading={modelStatus} action={{ label: "Open model setup", run: openSetup }}>
        {config.model && <p className="setup-health-detail">{config.model}</p>}
        {advanced && model && <p className="setup-health-detail">
          Loaded context {model.loaded_context?.toLocaleString() ?? "unknown"} · advertised context {model.advertised_context?.toLocaleString() ?? "unknown"}
        </p>}
      </HealthRow>
      <HealthRow title="Memory Core" icon={Brain} reading={memoryStatus} action={{ label: "Open Memory Core", run: openMemory }}>
        {advanced && local?.embedding !== undefined && <p className="setup-health-detail">
          {local.embedding ? `Optional embedding model configured: ${local.embedding}. Availability is checked during use.`
            : "No optional embedding model configured."}
        </p>}
      </HealthRow>
      {openVoice && <HealthRow title="Voice" icon={AudioLines} reading={voiceStatus} action={{ label: "Voice Settings", run: openVoice }}>
        {advanced && audio && <p className="setup-health-detail">
          {audio.voices.length} playback voices · {audio.devices.length} input devices
        </p>}
      </HealthRow>}
      <HealthRow title="Storage and database" icon={Database}
        reading={storageReading(local?.storage, local?.integrity, storageLabel(local?.integrity ?? null))}
        action={{ label: "Open Settings", run: openSettings }}>
        {advanced && <p className="setup-health-detail">
          Schema {local?.integrity?.schema ?? "unknown"} · {local?.storage?.backup_count ?? "unknown"} backups
          {local?.integrity && ` · checked ${new Date(local.integrity.checked_unix * 1000).toLocaleString()}`}
        </p>}
      </HealthRow>
      <HealthRow title="System resources" icon={Activity} reading={pressureStatus}>
        {resource?.physical_bytes != null && <p className="setup-health-detail">{inboxBytes(resource.physical_bytes)} memory installed</p>}
        {advanced && inventory?.hardware && <p className="setup-health-detail">
          {inventory.hardware.architecture}
          {inventory.hardware.macos_major != null && ` · macOS ${inventory.hardware.macos_major}`}
          {" · "}{inventory.hardware.logical_cpus ?? "unknown"} logical CPUs · {inboxBytes(resource?.swap_used_bytes)} swap used
        </p>}
      </HealthRow>
      {advanced && <>
        <HealthRow title="Sandbox" icon={Box} reading={runtimeStatus} announce action={{
          label: checkingRuntime ? "Checking Sandbox…" : "Check Sandbox",
          busy: checkingRuntime, run: () => { void checkRuntime(); },
        }}>
          {runtime && <p className="setup-health-detail">
            {runtime.backend} · {runtime.guest} · network {runtime.network} · {runtime.profiles.filter(({ available }) => available).length} available profiles
          </p>}
        </HealthRow>
        <HealthRow title="MCP integrations" icon={Plug} reading={mcpStatus}
          action={{ label: "Plugin Manager", run: openTools }}
        />
      </>}
    </ul>
    {children}
    {advanced && advancedDetails && <div className="setup-health-advanced">
      <details onToggle={(event) => setShowTechnicalDetails(event.currentTarget.open)}>
        <summary><CircleHelp size={14} aria-hidden="true" /> Detailed diagnostics</summary>
        {showTechnicalDetails && advancedDetails}
      </details>
    </div>}
  </section>;
}

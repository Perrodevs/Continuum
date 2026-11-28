import { contextLabel } from "./planningView";
import { version } from "../package.json";
import { lazy, Suspense, useCallback, useEffect, useId, useRef, useState, type FormEvent, type Ref, type SetStateAction } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import {
  Activity, FlaskConical, ArrowDown, ArrowRight, ArrowUp, AudioLines, Blocks, Brain, ChevronDown, CircleHelp,
  Clock3, Cpu, Database, Ellipsis, FolderClosed, FolderOpen, GitBranch, History, Layers3, MessageSquare, Mic,
  PanelLeftClose, PanelLeftOpen, Plus, Settings, ShieldCheck, Sparkles, Square, Terminal, Workflow, X,
} from "lucide-react";
import { api, providers, type Conversation, type Incident, type Message, type MemoryNotice, type Mode, type ModelConfig, type Status, type Usage, type Workspace } from "./api";
import { CheckpointsPanel, MemoryPanel, ModelsPanel, PermissionsPanel, SettingsPanel, WorkspacesPanel } from "./Panels";
import AgentCore from "./AgentCore";
import AppearanceSettings, { appearanceApi, defaultAppearance } from "./AppearanceSettings";
import Presence from "./Presence";
import { presence, type PresenceLease } from "./presenceState";
import { useNativePresence } from "./nativePresence";

import { ContextInspector, RecoveryDialog, TasksPanel } from "./ContinuityPanels";
import { IntegrityPanel } from "./IntegrityPanels";
import { PluginManager, ToolComposer, ToolInspector } from "./ToolPanels";
import mark from "./mark.svg";
import VoicePanel from "./VoicePanel";
import VoiceSettingsPanel from "./VoiceSettingsPanel";
import { voiceApi, type VoiceSend } from "./voiceApi";
import { voiceModeAvailable } from "./featureAvailability";
import { readDraft, writeDraft, type ConversationDrafts } from "./conversationDrafts";
import { createProviderProbe, type ProviderConnection } from "./providerConnection";
import { setupApi, type Experience, type SetupInventory } from "./setupApi";
import { ExperienceControls, SimpleMemory, SimpleSettings } from "./ExperienceSettings";
import SetupDownloads, { useVoiceArtifactDownload } from "./SetupDownloads";
import PersonalityStudio, { ProfilePicker } from "./PersonalityStudio";
import { personalityApi, type Profile, type Selection } from "./personalityApi";
import { exampleScene } from "./visualScene";

const BenchmarkPanel = lazy(() => import("./BenchmarkPanel"));
const SetupWizard = lazy(() => import("./SetupWizard"));
const SetupHealth = lazy(() => import("./SetupHealth"));
const MarkdownBody = lazy(() => import("./MarkdownBody"));
const VisualExplanation = lazy(() => import("./VisualExplanation"));

const modes = [
  ["Chat", MessageSquare, "Ask questions, explore ideas, and write with a local AI model."],
  ["Agent", Terminal, "Plan work in a project folder and review operations before they run."],
] as const;
const system = [
  ["Models", Layers3, "Connect to a local AI server and choose the model that answers."],
  ["Memory Core", Brain, "Review what Continuum remembers and where saved information came from."],
  ["Checkpoints", History, "Inspect saved task progress and review recovery after an interruption."],
  ["Personality Studio", Sparkles, "Choose how Continuum speaks and presents itself."],
  ["Voice Settings", AudioLines, "Set up dictation and spoken replies."],
  ["Settings", Settings, "Change your experience mode and app preferences."],
  ["System Health", Activity, "Check your model connection, local storage, and optional features."],
] as const;
const developerTools = [
  ["Plugin Manager", Blocks, "Connect and review optional tools from local integrations."],
  ["Permissions", ShieldCheck, "Review and revoke what Continuum can access in each project."],
  ["Diagnostics", Activity, "Inspect detailed local status for troubleshooting."],
  ["Genesis Benchmark", FlaskConical, "Compare model performance on repeatable development tasks."],
] as const;
type NavItem = (typeof modes | typeof system | typeof developerTools)[number];
type Page = "Workspaces" | "Setup" | NavItem[0];
const uncheckedConnection: ProviderConnection = { state: "unchecked", checkedAt: null };
// If only this preference fails to load, keep recovery and developer controls available.
const fallbackExperience: Experience = { mode: "advanced", step: 0, completed: false, invitation_dismissed: true };
const defaultConfig: ModelConfig = { provider: "lm_studio", model: "", context_limit: 8192 };

export default function App() {
  useNativePresence();
  const [appearance, setAppearance] = useState(defaultAppearance);
  const [appearanceReady, setAppearanceReady] = useState(false);
  const [appearanceRevision, setAppearanceRevision] = useState(0);
  const [page, setPage] = useState<Page>("Chat");
  const mainView = useRef<HTMLElement>(null);
  const chatWelcomeHeading = useRef<HTMLHeadingElement>(null);
  const previousPage = useRef(page);
  useEffect(() => {
    const returningToChat = previousPage.current === "Setup" && page === "Chat";
    previousPage.current = page;
    if (returningToChat) {
      (chatWelcomeHeading.current ?? mainView.current)?.focus();
    } else if (["Settings", "Memory Core"].includes(page)) {
      mainView.current?.focus();
    }
  }, [page]);
  const [collapsed, setCollapsed] = useState(false);
  const [developerToolsOpen, setDeveloperToolsOpen] = useState(false);
  const [historyLimit, setHistoryLimit] = useState(20);
  const [convos, setConvos] = useState<Conversation[]>([]);
  const [selected, setSelected] = useState<number | null>(null);
  const [drafts, setDrafts] = useState<ConversationDrafts>({});
  const [workspaces, setWorkspaces] = useState<Workspace[]>([]);
  const [scope, setScope] = useState<number | null>(null);
  const [memoryNotice, setMemoryNotice] = useState<{ session: number; value: MemoryNotice } | null>(null);
  const [chatProject, setChatProject] = useState<number | null>(null);
  const [openWorkspace, setOpenWorkspace] = useState<number | null>(null);
  const [status, setStatus] = useState<Status>({ memory_count: 0, latest_checkpoint: null, include_pins: false, retrieve_memory: false });
  const [config, setConfig] = useState(defaultConfig);
  const [check, setCheck] = useState<{ key: string; result: ProviderConnection }>();
  const currentProviderProbe = useRef<{ key: string; probe: ReturnType<typeof createProviderProbe> }>(null);
  const providerKey = JSON.stringify([config.provider, config.endpoint ?? null]);
  const { state: connection, checkedAt, models: listedModels } = check?.key === providerKey ? check.result : uncheckedConnection;
  const configuredModelAvailable = listedModels?.includes(config.model);
  const [experience, setExperience] = useState<Experience>();
  const [experienceBusy, setExperienceBusy] = useState(false);
  const [wizardStep, setWizardStep] = useState<number>();
  const [inventory, setInventory] = useState<SetupInventory>();
  const [inspectingProviders, setInspectingProviders] = useState(false);
  const [inventoryFailed, setInventoryFailed] = useState(false);
  const [voiceEnabled, setVoiceEnabled] = useState(false);
  const modeSelect = useRef<HTMLSelectElement>(null);
  const restoreModeFocus = useRef(false);
  useEffect(() => {
    if (page === "Settings" && restoreModeFocus.current) {
      modeSelect.current?.focus();
      restoreModeFocus.current = false;
    }
  }, [page, experience?.mode]);
  const experienceWriting = useRef(false);
  const inventoryRequest = useRef<Promise<SetupInventory> | null>(null);
  const [preview, setPreview] = useState<{ id: number; value: Usage } | null>(null);
  const [usage, setUsage] = useState<{ id: number; value: Usage } | null>(null);
  const [active, setActive] = useState<{ id: number; started: boolean; cancellable: boolean; text: string } | null>(null);
  const [error, setError] = useState("");
  const [revision, setRevision] = useState(0);
  const [booted, setBooted] = useState(false);
  const [inspector, setInspector] = useState(false);
  const [incidents, setIncidents] = useState<Incident[]>([]);
  const [reviewingRecovery, setReviewingRecovery] = useState(false);
  const [checkpointFocus, setCheckpointFocus] = useState<number | null>(null);
  const [notice, setNotice] = useState("");
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [personality, setPersonality] = useState<Selection | null>(null);
  const [personalityRevision, setPersonalityRevision] = useState(0);
  const [studioDirty, setStudioDirty] = useState(false);
  const personalityChanged = useCallback(() => setPersonalityRevision((value) => value + 1), []);
  const busy = useRef(false);
  const report = useCallback((reason: unknown) => setError(String(reason)), []);
  const refresh = useCallback(async () => {
    const [conversations, folders, appStatus] = await Promise.all([api.conversations(), api.workspaces(), api.status()]);
    setConvos(conversations);
    setWorkspaces(folders);
    setStatus(appStatus);
    return conversations;
  }, []);
  const refreshSafe = useCallback(() => { void refresh().catch(report); }, [refresh, report]);
  const loadExperience = useCallback(() => setupApi.preferences().catch((reason) => {
    report(reason);
    return fallbackExperience;
  }), [report]);

  useEffect(() => {
    let live = true;
    void appearanceApi.load().then((settings) => {
      if (live) { setAppearance(settings); setAppearanceReady(true); }
    }).catch((error) => { if (live) report(error); });
    return () => { live = false; };
  }, [appearanceRevision, report]);
  useEffect(() => {
    void Promise.all([refresh(), api.modelConfig(), api.incidents(), api.focusedSession(), loadExperience()]).then(([history, saved, pending, focus, preferences]) => {
      const previous = history.find((conversation) => conversation.id === focus
        && (conversation.mode === "chat" || preferences.mode === "advanced"))
        ?? history.find((conversation) => conversation.mode === "chat");
      setExperience(preferences);
      setSelected(previous?.id ?? null);
      setPage(previous?.mode === "agent" ? "Agent" : "Chat");
      setConfig(saved);
      setIncidents(pending);
      setBooted(true);
    }).catch(report);
  }, [refresh, report, loadExperience]);

  useEffect(() => {
    if (booted) void api.focusSession(selected).catch(report);
  }, [booted, selected, report]);

  const discover = useCallback((provider: ModelConfig["provider"], endpoint?: string | null) => {
    const current = currentProviderProbe.current;
    return current && current.key === JSON.stringify([provider, endpoint ?? null])
      ? current.probe.check() : api.discoverModels(provider, endpoint);
  }, []);

  useEffect(() => {
    if (!booted) return;
    const probe = createProviderProbe(
      () => api.discoverModels(config.provider, config.endpoint),
      (result) => setCheck({ key: providerKey, result }),
    );
    currentProviderProbe.current = { key: providerKey, probe };
    const refresh = () => { void probe.check().catch(() => {}); };
    const refreshOnFocus = () => {
      setInventory(undefined);
      refresh();
    };
    window.addEventListener("focus", refreshOnFocus);
    refresh();
    return () => {
      probe.dispose();
      currentProviderProbe.current = null;
      window.removeEventListener("focus", refreshOnFocus);
    };
  }, [booted, config.provider, config.endpoint, providerKey]);

  useEffect(() => {
    if (!voiceModeAvailable || !booted || page === "Voice Settings") return;
    let current = true;
    void voiceApi.settings().then((settings) => { if (current) setVoiceEnabled(settings.enabled); })
      .catch(() => { if (current) setVoiceEnabled(false); });
    return () => { current = false; };
  }, [booted, page]);

  useEffect(() => {
    if (selected === null || active) return;
    let current = true;
    void api.contextRuns(selected).then((runs) => {
      if (current) setUsage(runs[0] ? { id: selected, value: runs[0].usage } : null);
    }).catch(report);
    return () => { current = false; };
  }, [selected, revision, active, report]);

  const current = convos.find((item) => item.id === selected);
  const isChat = page === "Chat" || page === "Agent";
  const advanced = experience?.mode === "advanced";
  const newProject = page === "Agent" ? scope : advanced ? chatProject : null;
  useEffect(() => {
    if (!booted) return;
    let pending = true;
    void personalityApi.list().then((items) => { if (pending) setProfiles(items); })
      .catch((reason) => { if (pending) report(reason); });
    return () => { pending = false; };
  }, [booted, personalityRevision, report]);
  useEffect(() => {
    if (!booted) return;
    let pending = true;
    setPersonality(null);
    void personalityApi.effective(selected !== null ? { kind: "conversation", id: selected }
      : newProject !== null ? { kind: "project", id: newProject } : { kind: "global" })
      .then((value) => { if (pending) setPersonality(value); }).catch((reason) => { if (pending) report(reason); });
    return () => { pending = false; };
  }, [booted, selected, newProject, personalityRevision, report]);
  const operational = advanced || page === "Agent" || reviewingRecovery;
  const mode: Mode = page === "Agent" ? "agent" : "chat";
  const history = convos.filter((item) => item.mode === mode);
  const currentUsage = usage?.id === selected ? usage?.value : undefined;
  const contextualUsage = isChat ? (preview?.id === selected ? preview?.value : currentUsage) : undefined;
  const PageIcon = page === "Agent" ? Terminal : MessageSquare;
  const inviteSetup = page === "Chat" && booted && experience && !experience.completed
    && !experience.invitation_dismissed && selected === null && incidents.length === 0;
  const connectionLabel = connection === "online" ? "Server online"
    : connection === "offline" ? "Server offline"
    : connection === "checking" ? "Checking server" : "Server unchecked";
  const modelUnavailable = connection === "online" && configuredModelAvailable === false && !!config.model;

  function updateDraft(update: SetStateAction<string>, session = selected) {
    setDrafts((previous) => writeDraft(previous, mode, session, update));
  }

  function switchModel(next: ModelConfig) {
    setConfig(next); setPreview(null); setUsage(null);
    if (selected !== null) void api.previewContext(next,selected).then((value) => {
      if (value) setPreview({ id: selected, value });
    }).catch(report);
  }

  function leaveStudio() {
    return page !== "Personality Studio" || !studioDirty || window.confirm("Discard unsaved personality changes?");
  }

  async function changeExperience(next: Experience) {
    if (experienceWriting.current) throw new Error("Wait for the current setting to finish saving.");
    experienceWriting.current = true;
    setExperienceBusy(true);
    try { await setupApi.save(next); setExperience(next); }
    finally { experienceWriting.current = false; setExperienceBusy(false); }
  }

  function openSetup(initialStep?: number) {
    if (!experience || !leaveStudio()) return;
    setWizardStep(initialStep);
    setPage("Setup");
  }

  function inspectProviders() {
    if (inventoryRequest.current) return inventoryRequest.current;
    setInspectingProviders(true);
    setInventoryFailed(false);
    const request = setupApi.inventory().then((value) => {
      setInventory(value);
      void discover(config.provider, config.endpoint).catch(() => {});
      return value;
    }).catch((reason) => {
      setInventoryFailed(true);
      throw reason;
    }).finally(() => {
      inventoryRequest.current = null;
      setInspectingProviders(false);
    });
    inventoryRequest.current = request;
    return request;
  }

  const voiceDownload = useVoiceArtifactDownload(inspectProviders);
  const modelSettings = () => advanced ? navigate("Models") : openSetup(1);

  function navigate(target: Page) {
    if (target === "Voice Settings" && !voiceModeAvailable) return;
    if (target === page || !leaveStudio()) return;
    if (developerTools.some(([name]) => name === target)) setDeveloperToolsOpen(true);
    if (target === "Chat" || target === "Agent") {
      const wanted = target === "Agent" ? "agent" : "chat";
      if (current?.mode !== wanted) {
        setSelected(readDraft(drafts, wanted, null).trim() ? null
          : convos.find((item) => item.mode === wanted)?.id ?? null);
      }
    }
    setPage(target);
  }

  function openSession(id: number) {
    if (!leaveStudio()) return;
    const conversation = convos.find((row) => row.id === id);
    if (!conversation) { report("The conversation is unavailable."); return; }
    setSelected(id);
    setPage(conversation.mode === "agent" ? "Agent" : "Chat");
    setRevision((value) => value + 1);
  }

  async function resolveIncident(incident: Incident, resume: boolean, fresh = false) {
    if (resume) {
      if (incident.checkpoint_id === null) throw new Error("No verified checkpoint is available.");
      const evidence = await api.reviewCheckpoint(incident.checkpoint_id);
      if (!["matches", "no_workspace"].includes(evidence.state)) {
        throw new Error("Workspace evidence did not match. Review the checkpoint or open the conversation.");
      }
    }
    await api.dismissRecovery(incident.message_id);
    setIncidents((items) => items.filter((row) => row.message_id !== incident.message_id));
    setReviewingRecovery(false);
    if (fresh) { setPage("Chat"); setSelected(null); setRevision((value) => value + 1); }
    else openSession(incident.session);
    if (resume) setNotice("Session reopened with saved history and tasks.");
  }

  async function createPlan() {
    try {
      const id = await api.newConversation("agent", scope);
      await refresh();
      setSelected(id);
    } catch (reason) { report(reason); }
  }

  function restored() {
    setAppearanceReady(false);
    setAppearanceRevision((value) => value + 1);
    setSelected(null); setOpenWorkspace(null); setScope(null); setUsage(null); setCheckpointFocus(null);
    setReviewingRecovery(false);
    setChatProject(null); setDrafts({}); personalityChanged();
    void Promise.all([refresh(), api.modelConfig(), api.incidents(), loadExperience()]).then(([, config, pending, preferences]) => {
      setExperience(preferences); setConfig(config); setIncidents(pending); setRevision((value) => value + 1); setBooted(true);
    }).catch(report);
  }

  function newSession() {
    if (!leaveStudio()) return;
    if (!isChat) setPage("Chat");
    setSelected(null);
    setDrafts((previous) => writeDraft(previous, mode, null, ""));
    setRevision((value) => value + 1);
  }

  async function addWorkspace() {
    if (!leaveStudio()) return;
    try {
      const path = await open({ directory: true, multiple: false, title: "Add a Continuum workspace" });
      if (typeof path !== "string") return;
      const id = await api.addWorkspace(path);
      setOpenWorkspace(id);
      setPage("Workspaces");
      await refresh();
    } catch (reason) { report(reason); }
  }

  async function send(input: string | null, voice?: VoiceSend, onSessionCreated?: (id: number) => void) {
    if (voice?.signal.aborted || busy.current || !booted) return false;
    if (!config.model && (input === null || !(await api.canHandleMemoryRequest(input).catch(() => false)))) return false;
    if (busy.current) return false;
    busy.current = true;
    setError(""); setPreview(null); setMemoryNotice(null);
    let id = selected;
    let started = false;
    let assistant: number | null = null;
    let cancel: (() => void) | undefined;
    let activity: PresenceLease | undefined;
    try {
      if (id === null) {
        if (input === null) return false;
        id = await api.newConversation(mode, newProject);
        onSessionCreated?.(id);
        setSelected(id);
        refreshSafe();
      }
      if (voice?.signal.aborted) return false;
      const conversationId = id;
      activity = presence.begin("chat", conversationId);
      if (voice) {
        cancel = () => { void api.stop(conversationId).catch(report); };
        voice.signal.addEventListener("abort", cancel, { once: true });
      }
      setActive({ id, started: false, cancellable: false, text: "" });
      const outcome = await api.generate(id, input, config, (event) => {
        if (event.type === "preparing") {
          setActive((previous) => previous?.id === conversationId ? { ...previous, cancellable: true } : previous);
          activity?.update("thinking");
          if (voice?.signal.aborted) cancel?.();
          return;
        }
        if (event.type === "started") {
          started = true;
          activity?.update("thinking");
          assistant = event.assistant_id;
          if (voice?.signal.aborted) cancel?.();
          else voice?.started();
          setActive({ id: conversationId, started: true, cancellable: true, text: "" });
          setUsage({ id: conversationId, value: event.usage });
          setRevision((value) => value + 1);
          return;
        }
        if (event.type === "memory") {
          setMemoryNotice({ session: conversationId, value: event.notice });
          refreshSafe();
          return;
        }
        if (event.text.trim()) activity?.update("responding");
        setActive((previous) => previous?.id === conversationId ? { ...previous, text: previous.text + event.text } : previous);
      });
      activity.update(outcome === "cancelled" ? "interrupted" : "idle");
      if (outcome === "complete") void discover(config.provider, config.endpoint).catch(() => {});
      if ((outcome === "complete" || outcome === "memory_handled") && !voice?.signal.aborted) voice?.completed(assistant);
      return outcome !== "cancelled" || started;
    } catch (reason) {
      activity?.update(voice?.signal.aborted ? "interrupted" : "error");
      report(reason);
      return started;
    } finally {
      if (cancel) voice?.signal.removeEventListener("abort", cancel);
      await refresh().catch(report);
      setActive(null);
      setRevision((value) => value + 1);
      busy.current = false;
    }
  }

  const settingsControls = experience && <ExperienceControls mode={experience.mode} busy={experienceBusy}
    selectRef={modeSelect} choose={(mode) => {
      restoreModeFocus.current = mode !== experience.mode;
      void changeExperience({ ...experience, mode }).catch((reason) => { restoreModeFocus.current = false; report(reason); });
    }}
    openSetup={() => openSetup()} openHealth={() => navigate("System Health")} />;
  const openVoiceSettings = voiceModeAvailable ? () => navigate("Voice Settings") : undefined;
  const navItem = ([name, Icon, description]: NavItem) => <button key={name} title={description}
    aria-label={name} aria-description={description}
    className={"nav-item " + (page === name ? "chosen" : "")} aria-current={page === name ? "page" : undefined}
    onClick={() => navigate(name)}><Icon size={16} /><span>{name}</span></button>;

  return <div className={"app" + (collapsed ? " compact" : "")}>
    <header className="topbar">
      <button className="icon sidebar-toggle" title={collapsed ? "Expand sidebar" : "Collapse sidebar"}
        aria-expanded={!collapsed} aria-controls="desktop-sidebar" onClick={() => setCollapsed(!collapsed)}>
        {collapsed ? <PanelLeftOpen size={17} /> : <PanelLeftClose size={17} />}
      </button>
      <div className="brand"><img src={mark} alt="" /><strong>Continuum</strong></div>
      <div className="top-actions">
        {appearanceReady && appearance.enabled && <Presence mode={appearance.mode} motion={appearance.motion && page !== "Settings"}
          speed={appearance.speed} personality={personality?.profile.definition} />}
        <button className="model-chip" title={modelUnavailable ? "The selected model was not found on this server. Review model setup." : "Choose which local model to use"}
          aria-label={config.model ? `Change local model: ${config.model}` : "Choose a model"} onClick={modelSettings}>
          <Cpu size={14} /><span>{config.model || "Choose a model"}</span><ChevronDown size={13} />
        </button>
        <button className={"provider-chip " + connection}
          title={checkedAt ? `Last checked ${new Date(checkedAt).toLocaleTimeString()} · Open System Health` : `Check ${providers[config.provider]} and other local services`}
          aria-label={`${connectionLabel}. Open System Health`} onClick={() => {
            if (booted) void discover(config.provider, config.endpoint).catch(() => {});
            navigate("System Health");
          }}>
          <i className={"connection " + connection} aria-hidden="true" />{connectionLabel}
        </button>
      </div>
    </header>
    <aside className="sidebar" id="desktop-sidebar">
      <button className="new-button" title={mode === "agent" ? "New planning session" : "New chat"} onClick={newSession}><Plus size={17} /><span>{mode === "agent" ? "New session" : "New chat"}</span></button>
      <nav className="sidebar-scroll" aria-label="Continuum navigation">
        <div className="nav-group">
          {operational && <div className="nav-label">MODES</div>}
          {modes.filter(([name]) => operational || name === "Chat").map(navItem)}
        </div>
        {operational && <div className="nav-group nav-divider">
          <div className="nav-label">WORKSPACES</div>
          <button title="Browse the local folders you’ve added" aria-label="All workspaces" className={"nav-item " + (page === "Workspaces" && openWorkspace === null ? "chosen" : "")}
            aria-current={page === "Workspaces" && openWorkspace === null ? "page" : undefined}
            onClick={() => { setOpenWorkspace(null); navigate("Workspaces"); }}><FolderOpen size={16} /><span>All workspaces</span></button>
          {workspaces.map((project) => <button key={project.id} title={project.name}
            className={"nav-item workspace-link " + (page === "Workspaces" && openWorkspace === project.id ? "chosen" : "")}
            aria-current={page === "Workspaces" && openWorkspace === project.id ? "page" : undefined}
            onClick={() => { setOpenWorkspace(project.id); navigate("Workspaces"); }}>
            <FolderClosed size={15} /><span>{project.name}</span>
          </button>)}
          <button title="Choose a local project folder to add as a workspace" aria-label="Add folder" className="nav-item add-workspace" onClick={() => void addWorkspace()}><Plus size={15} /><span>Add folder</span></button>
        </div>}
        <div className={operational ? "nav-group nav-divider" : "nav-group"}>
          {operational && <div className="nav-label">SYSTEM</div>}
          {system.filter(([name]) => (operational || name === "Settings" || name === "Memory Core")
            && (name !== "Voice Settings" || voiceModeAvailable)).map(navItem)}
          {operational && <details className="developer-nav" open={developerToolsOpen}
            onToggle={(event) => setDeveloperToolsOpen(event.currentTarget.open)}>
            <summary className="nav-item" title="Developer tools" aria-label="Developer tools">
              <Terminal size={16} /><span>Developer tools</span><ChevronDown className="developer-nav-chevron" size={13} />
            </summary>
            {developerTools.map(navItem)}
          </details>}
        </div>
        {history.length > 0 && <div className="sidebar-history nav-divider">
          <div className="nav-label">RECENT {mode === "agent" ? "SESSIONS" : "CHATS"}</div>
          {history.slice(0, historyLimit).map((item) => <button key={item.id} title={item.title}
            className={"nav-item history-item " + (isChat && item.id === selected ? "current" : "")} aria-current={isChat && item.id === selected ? "true" : undefined}
            onClick={() => openSession(item.id)}>
            <MessageSquare size={13} /><span>{item.title}</span>
          </button>)}
          {history.length > historyLimit && <button className="nav-item" onClick={() => setHistoryLimit((limit) => limit + 20)}>
            <Plus size={13} /><span>Show more history</span></button>}
        </div>}
      </nav>
      <div className="sidebar-foot" title={`PoshoDEV · ${version} Alpha`}><span>PoshoDEV</span><small>{version} Alpha</small></div>
    </aside>
    <main className="main" ref={mainView} tabIndex={-1} aria-label={page === "Chat" ? current?.title || "Chat" : undefined}>
      {isChat && <header className="pagebar">
        <div className="crumb"><PageIcon size={16} /><strong>{page}</strong>
          {isChat && current && <><span className="separator">/</span><span className="crumb-title">{current.title}</span></>}</div>
        <div className="top-actions">
          {operational && <ProfilePicker profiles={profiles} selection={personality} session={selected} disabled={!!active}
            studio={() => navigate("Personality Studio")} select={(profile) => {
              if (selected !== null) void personalityApi.select({ kind: "conversation", id: selected }, profile)
                .then(personalityChanged).catch(report);
            }} />}
          {current && isChat && <ConversationMenu key={current.id} current={current} disabled={active?.id === selected}
            onSave={refreshSafe} onDelete={() => { updateDraft("", current.id); setSelected(null); refreshSafe(); }} />}
        </div>
      </header>}
      {error && <div role="alert" className="alert"><span>{error}</span><button className="icon" title="Dismiss error" onClick={() => setError("")}><X size={16} /></button></div>}
      {notice && <div role="status" className="alert notice"><span>{notice}</span><button className="icon" title="Dismiss status" onClick={() => setNotice("")}><X size={16} /></button></div>}
      {voiceModeAvailable && voiceDownload.busy && page !== "System Health" && <div className="alert notice">
        <span role="status">Voice setup in progress.</span>
        <button className="soft-button" onClick={() => navigate("System Health")}>View progress</button>
      </div>}
      {page === "Agent" && (selected === null
        ? <div className="plan-create"><button className="button" onClick={() => void createPlan()}>Create planning session</button></div>
        : <TasksPanel key={`${selected}-${revision}`} session={selected} hasWorkspace={current?.workspace_id != null} refresh={refreshSafe} report={report} />)}
      {page === "Agent" && selected !== null && (current?.workspace_id != null
        ? <AgentCore key={selected} session={selected} workspace={current.workspace_id} config={config} personality={personality?.profile.definition} changed={refreshSafe} />
        : current && <p className="subtle plan-create">Choose a workspace when starting a new session to use Agent Core.</p>)}
      {isChat && <ChatView key={page} mode={mode} welcomeHeading={chatWelcomeHeading} selected={selected} current={current} revision={revision} active={active}
        usage={currentUsage} workspace={newProject} workspaces={workspaces} setScope={mode === "agent" ? setScope : setChatProject} canSend={booted && !!config.model}
        advanced={operational} voiceEnabled={voiceModeAvailable && (advanced || voiceEnabled)}
        draft={readDraft(drafts, mode, selected)} setDraft={updateDraft}
        modelIssue={!config.model ? "Choose a local model to get AI replies."
          : connection === "offline" ? `Start the local server in ${providers[config.provider]} and check the connection.`
            : modelUnavailable ? "The selected model wasn’t found. Check which models your local server lists." : null}
        setup={inviteSetup && experience ? { open: () => openSetup(), busy: experienceBusy,
          dismiss: () => { void changeExperience({ ...experience, invitation_dismissed: true }).catch(report); } } : undefined}
        send={send} stop={() => active && void api.stop(active.id).catch(report)} models={modelSettings}
        report={report} model={config.model} voiceSettings={openVoiceSettings}
        memoryNotice={memoryNotice?.session === selected ? memoryNotice.value : null} memoryCore={() => navigate("Memory Core")}
        voiceProfile={personality ? { id: personality.profile.id, name: personality.profile.definition.name } : null} />}
      {page === "Workspaces" && <WorkspacesPanel workspaces={workspaces} selected={openWorkspace} setSelected={setOpenWorkspace} addWorkspace={addWorkspace} report={report} />}
      {page === "Memory Core" && (operational
        ? <MemoryPanel workspaces={workspaces} refresh={refreshSafe} report={report} context={() => setInspector(true)} checkpoints={() => navigate("Checkpoints")} diagnostics={() => navigate("Diagnostics")} />
        : <SimpleMemory changed={refreshSafe} />)}
      {page === "Checkpoints" && <CheckpointsPanel conversations={convos} selected={selected} initial={checkpointFocus} refresh={refreshSafe} report={report}
        openSession={openSession} />}
      {page === "Models" && <ModelsPanel config={config} setConfig={switchModel} report={report} discover={discover} selected={selected} refresh={refreshSafe} />}
      {page === "Personality Studio" && <PersonalityStudio profiles={profiles} workspaces={workspaces} conversations={convos}
        session={selected} project={current?.workspace_id ?? openWorkspace ?? newProject} config={config}
        refresh={personalityChanged} onDirty={setStudioDirty} />}
      {voiceModeAvailable && page === "Voice Settings" && <VoiceSettingsPanel profiles={profiles} />}
      {page === "Plugin Manager" && <PluginManager />}
      {page === "Permissions" && <PermissionsPanel workspaces={workspaces} refresh={refreshSafe} report={report} />}
      {page === "Genesis Benchmark" && <Suspense fallback={<p>Loading benchmark…</p>}><BenchmarkPanel /></Suspense>}
      {page === "Diagnostics" && <IntegrityPanel config={config} report={report} />}
      {page === "Settings" && (advanced
        ? <SettingsPanel status={status} refresh={refreshSafe} report={report} restored={restored} experience={settingsControls}
          appearance={appearanceReady && <AppearanceSettings settings={appearance} apply={setAppearance} report={report} />} />
        : <SimpleSettings controls={settingsControls} openModel={modelSettings}
          openMemory={() => navigate("Memory Core")} openVoice={openVoiceSettings} />)}
      {page === "Setup" && experience && <Suspense fallback={<p className="panel subtle" role="status">Opening Setup Wizard…</p>}><SetupWizard config={config} progress={experience} initialStep={wizardStep}
        saveProgress={(step, completed) => changeExperience({
          ...experience, step: experience.completed ? experience.step : step, completed: experience.completed || completed, invitation_dismissed: true,
        })}
        saveModel={async (next) => { await api.saveConfig(next, selected); switchModel(next); }} discover={inspectProviders}
        close={() => {
          if (!experience.invitation_dismissed) {
            void changeExperience({ ...experience, invitation_dismissed: true }).then(() => navigate("Chat")).catch(report);
          } else navigate("Chat");
        }} openDependencies={() => navigate("System Health")} /></Suspense>}
      {page === "System Health" && <Suspense fallback={<p className="panel subtle" role="status">Opening System Health…</p>}><SetupHealth advanced={advanced} config={config} inventory={inventory}
        inspectingProviders={inspectingProviders} inventoryFailed={inventoryFailed}
        configuredConnection={connection} configuredModelAvailable={configuredModelAvailable}
        providerCheckedAt={checkedAt}
        inspectProviders={() => { void inspectProviders().catch(() => {}); }}
        openSettings={() => navigate("Settings")} openSetup={() => openSetup(1)}
        openMemory={() => navigate("Memory Core")} openVoice={openVoiceSettings}
        openTools={() => { if (advanced) navigate("Plugin Manager"); else navigate("Settings"); }}
        advancedDetails={<button className="button" onClick={() => navigate("Diagnostics")}>Open developer diagnostics</button>}>
        {voiceModeAvailable && <SetupDownloads artifact={inventory?.dependencies.find((item) => item.id === "whisper_base")}
          download={voiceDownload} inspect={() => { void inspectProviders().catch(() => {}); }} />}
      </SetupHealth></Suspense>}
    </main>
    {inspector && <ContextInspector session={selected} revision={revision} close={() => setInspector(false)}
      memory={() => { setInspector(false); navigate("Memory Core"); }} report={report} />}
    {!reviewingRecovery && incidents.length > 0 && <RecoveryDialog incidents={incidents} action={resolveIncident} review={(id) => {
      setCheckpointFocus(id); setReviewingRecovery(true); setPage("Checkpoints");
    }} />}
    {reviewingRecovery && <button className="button recovery-return" onClick={() => setReviewingRecovery(false)}>Return to recovery</button>}
    <footer className={"statusbar" + (operational ? "" : " statusbar-simple")} aria-label="Application status">
      {operational && <div className="status-metrics">
        <div className="metric">
          <span><AudioLines size={14} /> {contextLabel(page === "Agent")}</span>
          <button title="Open conversation context inspector" onClick={() => setInspector(true)}>{contextualUsage ? `≈ ${Math.round(contextualUsage.estimated * 100 / (contextualUsage.usable ?? contextualUsage.limit - contextualUsage.reserved))}%` : "Inspect"}</button>
          <div className="metric-detail">
            {contextualUsage && <progress max={contextualUsage.usable ?? contextualUsage.limit - contextualUsage.reserved} value={contextualUsage.estimated} aria-label="Estimated context usage" />}
            <span>{contextualUsage ? `${contextualUsage.estimated.toLocaleString()} / ${contextualUsage.limit.toLocaleString()} tokens${preview?.id === selected ? " · Preview" : ""}` : `Limit: ${config.context_limit.toLocaleString()} tokens`}</span>
          </div>
        </div>
        <div className="metric"><span><Database size={14} /> Memory records</span>
          <button title="Open Memory Core" onClick={() => navigate("Memory Core")}>{booted ? status.memory_count.toLocaleString() : "—"}</button>
        </div>
        <div className="metric metric-checkpoint"><span><Clock3 size={14} /> Latest checkpoint</span>
          <button title={status.latest_checkpoint ?? "Open Checkpoints"} onClick={() => navigate("Checkpoints")}>{status.latest_checkpoint || "None yet"}</button>
        </div>
      </div>}
      <div className="status-meta">{!operational && <button className="soft-button" onClick={() => navigate("System Health")}><Activity size={14} /> System Health</button>}
        <span>{config.model ? providers[config.provider] : "No model selected"}</span>{!appearance.enabled && active &&
        <span><i className="pulse" />Generating</span>}</div>
    </footer>
  </div>;
}

function ConversationMenu({ current, disabled, onSave, onDelete }: {
  current: Conversation; disabled: boolean; onSave: () => void; onDelete: () => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const heading = useId();
  const [title, setTitle] = useState(current.title);
  const [prompt, setPrompt] = useState(current.system_prompt);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [failure, setFailure] = useState("");
  const [saving, setSaving] = useState(false);

  async function change(work: () => Promise<unknown>, done: () => void) {
    setSaving(true);
    setFailure("");
    try { await work(); dialog.current?.close(); done(); }
    catch (reason) { setFailure(String(reason)); }
    finally { setSaving(false); }
  }

  return <>
    <button ref={trigger} className="icon ellipsis" title="Conversation settings" aria-label="Conversation settings" disabled={disabled} onClick={() => {
      setTitle(current.title); setPrompt(current.system_prompt); setFailure(""); setConfirmDelete(false); dialog.current?.showModal();
    }}><Ellipsis size={19} /></button>
    <dialog ref={dialog} aria-labelledby={heading} onClose={() => trigger.current?.focus()} onCancel={(event) => { if (saving) event.preventDefault(); }}>
      <form onSubmit={(event) => {
        event.preventDefault();
        if (!saving) void change(() => api.editConversation(current.id, title, prompt), onSave);
      }}>
        <h2 id={heading}>Conversation settings</h2>
        {failure && <p role="alert" className="error-text">{failure}</p>}
        <label>Title<input value={title} disabled={saving} onChange={(event) => setTitle(event.target.value)} maxLength={120} required /></label>
        <label>System prompt<textarea value={prompt} disabled={saving} onChange={(event) => setPrompt(event.target.value)} rows={5} /></label>
        <div className="toolbar dialog-actions">
          <button type="button" className="button danger" disabled={saving} onClick={() => {
            if (!confirmDelete) { setConfirmDelete(true); return; }
            void change(() => api.deleteConversation(current.id), onDelete);
          }}>{confirmDelete ? "Confirm delete" : "Delete conversation"}</button>
          <button type="button" className="button" disabled={saving} onClick={() => dialog.current?.close()}>Cancel</button>
          <button className="button accent" disabled={saving}>Save</button>
        </div>
      </form>
    </dialog>
  </>;
}

type ChatProps = {
  mode: Mode; selected: number | null; current?: Conversation; revision: number; advanced: boolean; voiceEnabled: boolean;
  welcomeHeading: Ref<HTMLHeadingElement>;
  draft: string; setDraft: (update: SetStateAction<string>, session?: number | null) => void; modelIssue: string | null;
  setup?: { open: () => void; dismiss: () => void; busy: boolean };
  active: { id: number; started: boolean; cancellable: boolean; text: string } | null; usage?: Usage;
  workspace: number | null; workspaces: Workspace[]; setScope: (id: number | null) => void; canSend: boolean;
  memoryNotice: MemoryNotice | null; memoryCore: () => void;
  model: string; voiceProfile: { id: string; name: string } | null; voiceSettings?: () => void;
  send: (input: string | null, voice?: VoiceSend, onSessionCreated?: (id: number) => void) => Promise<boolean>;
  stop: () => void; models: () => void; report: (reason: unknown) => void;
};

function ChatView({ mode, advanced, voiceEnabled, draft, setDraft, modelIssue, setup, selected, current, revision, active, usage, workspace, workspaces, setScope, canSend, send, stop, models, report, model, voiceProfile, voiceSettings, memoryNotice, memoryCore, welcomeHeading }: ChatProps) {
  const [showVoice, setShowVoice] = useState(false);
  const [showVisualExample, setShowVisualExample] = useState(false);
  const [messages, setMessages] = useState<Message[]>([]);
  const [loading, setLoading] = useState(false);
  const scroll = useRef<HTMLDivElement>(null);
  const input = useRef<HTMLTextAreaElement>(null);
  const voiceTrigger = useRef<HTMLButtonElement>(null);
  const follow = useRef(true);
  const visibleStream = selected !== null && active?.id === selected ? active : null;
  useEffect(() => {
    setMessages([]);
    follow.current = true;
  }, [selected]);
  useEffect(() => {
    if (selected === null) { setLoading(false); return; }
    let cancelled = false;
    setLoading(true);
    void api.messages(selected).then((items) => { if (!cancelled) setMessages(items); }).catch((reason) => {
      if (!cancelled) report(reason);
    }).finally(() => { if (!cancelled) setLoading(false); });
    return () => { cancelled = true; };
  }, [selected, revision, report]);
  useEffect(() => {
    if (follow.current && scroll.current) scroll.current.scrollTop = scroll.current.scrollHeight;
  }, [messages, visibleStream?.text, visibleStream?.started]);

  async function submit(event?: FormEvent) {
    event?.preventDefault();
    const submitted = draft;
    if (!submitted.trim() || active) return;
    setDraft("");
    follow.current = true;
    let session = selected;
    const accepted = await send(submitted, undefined, (id) => { session = id; });
    if (!accepted) {
      setDraft((value) => value || submitted, session);
      if (!canSend) models();
    }
  }

  const agent = mode === "agent";
  const project = workspaces.find((item) => item.id === (selected === null ? workspace : current?.workspace_id));
  const examples = agent ? [
    { icon: Workflow, title: "Plan a change", description: "Break down a feature", prompt: "Help me plan a feature. Start by asking me about its requirements and constraints." },
    { icon: GitBranch, title: "Review a design", description: "Think through trade-offs", prompt: "Help me review an architecture proposal. Ask me for the proposal and the constraints first." },
  ] : [
    { icon: CircleHelp, title: "Explain a topic", description: "Learn with a concrete example", prompt: "Explain how an AI model runs locally, with a simple example." },
    { icon: Sparkles, title: "Draft a message", description: "Start with a short, editable draft", prompt: "Help me write a short introduction for a project. Ask who it’s for and what the project does." },
  ];
  return <section className="chat">
    {(agent || (advanced && selected === null && workspaces.length > 0) || project) && <div className="agent-toolbar">
      {agent && <><span className="plan-label"><Workflow size={14} /> Plan</span><span className="subtle">Conversation</span></>}
      {selected === null && advanced ? <select aria-label={agent ? "Planning workspace" : "Chat workspace"} value={workspace ?? ""} onChange={(event) => setScope(event.target.value ? Number(event.target.value) : null)}>
        <option value="">No workspace</option>{workspaces.map((item) => <option key={item.id} value={item.id}>{item.name}</option>)}
      </select> : <span className="subtle">{workspaces.find((item) => item.id === current?.workspace_id)?.name || "No workspace"}</span>}
    </div>}
    <div className="chat-scroll" ref={scroll} onScroll={(event) => {
      const node = event.currentTarget;
      follow.current = node.scrollHeight - node.scrollTop - node.clientHeight < 80;
    }}>
      {!messages.length && !visibleStream ? (loading ? <span className="loading">Loading conversation…</span> : <div className={"welcome" + (agent ? " agent-welcome" : "")}>
        {agent ? <div className="agent-intro">
          <div className="agent-kicker"><img src={mark} alt="" /> CONTINUUM AGENT</div>
          <h1>What are we building?</h1>
          <p>{project ? `Describe what to change in ${project.name}. Review proposed operations before approving them.`
            : "Describe a coding goal to start a plan. Add a project folder to inspect its files and review proposed changes."}</p>
        </div> : <div className="welcome-brand">
          <img src={mark} alt="" />
          <h1 ref={selected === null ? welcomeHeading : undefined} tabIndex={-1}>{setup ? "Welcome to Continuum" : "Start a conversation"}</h1>
          <p>Chat with AI models that run on your Mac. Continuum keeps your conversations here so you can pick up later.</p>
          <div className="welcome-actions">
            <button type="button" className="button accent" onClick={setup?.open ?? (modelIssue ? models : () => input.current?.focus())}>
              {setup ? "Set up Continuum" : modelIssue ? (model ? "Review model setup" : "Choose a local model") : "Write a message"}
              <ArrowRight size={15} aria-hidden="true" />
            </button>
            {setup && <button type="button" className="button" disabled={setup.busy} onClick={setup.dismiss}>Later</button>}
          </div>
        </div>}
        <div className="suggestions" role="group" aria-label="Example prompts">{examples.map(({ icon: Icon, title, description, prompt }) => <button type="button" key={title}
          title="Put this example in the message box" onClick={() => { setDraft(prompt); input.current?.focus(); }}>
          <Icon size={17} className="suggest-icon" /><span><strong>{title}</strong><small>{description}</small></span><ArrowRight size={15} className="suggest-arrow" />
        </button>)}</div>
        {!agent && <div className="visual-demo">
          <button type="button" className="soft-button self-start" aria-expanded={showVisualExample}
            onClick={() => setShowVisualExample(!showVisualExample)}>{showVisualExample ? "Hide visual example" : "Try a visual explanation"}</button>
          {showVisualExample && <>
            <Suspense fallback={<p role="status">Loading visual explanation…</p>}>
              <VisualExplanation scene={exampleScene} />
            </Suspense>
            <button type="button" className="button" onClick={() => {
              setDraft("Explain binary search with an animated diagram in three steps."); input.current?.focus();
            }}>Use a visual prompt</button>
          </>}
        </div>}
      </div>) : <div className="messages">
        {messages.filter((message) => message.status !== "streaming" || !visibleStream).map((message) =>
          <MessageCard key={message.id} role={message.role} text={message.content} status={message.status} model={message.model} diagnostic={message.diagnostic} visual={!agent} />)}
        {visibleStream && <MessageCard role="assistant" text={visibleStream.text} status="streaming" model={null} />}
      </div>}
    </div>
    {advanced && selected !== null && (!agent || current?.workspace_id == null) && <ToolInspector key={selected} session={selected} revision={revision} objective={messages.filter(message => message.role === "user").at(-1)?.content} />}
    <div className="composer-wrap">
      {!agent && voiceEnabled && voiceSettings && showVoice && <VoicePanel model={model} profile={voiceProfile} session={selected} chatBusy={!!active}
        settings={voiceSettings} close={() => { setShowVoice(false); voiceTrigger.current?.focus(); }} send={send}
        insert={(text) => { setDraft((value) => value ? `${value} ${text}` : text); setShowVoice(false); input.current?.focus(); }} />}
      {memoryNotice && <p className="context-note" role="status">
        {memoryNotice.outcome === "updated" || memoryNotice.outcome === "superseded" ? "Memory updated"
          : memoryNotice.outcome === "deleted" ? "Memory deleted"
          : memoryNotice.outcome === "matched" ? "Already saved"
          : memoryNotice.outcome === "suggested" ? "Memory suggestion ready for review"
          : memoryNotice.outcome === "blocked" ? "Sensitive text skipped by Memory"
          : memoryNotice.outcome === "failed" ? "Memory change failed"
          : "Memory needs clarification"}
        {memoryNotice.memory_id !== null && memoryNotice.outcome !== "deleted" && <button type="button" className="soft-button" onClick={memoryCore}>Inspect in Memory Core</button>}
      </p>}
      {advanced && usage?.stage === "warning" && <p className="context-note">Context is approaching its configured warning threshold.</p>}
      {advanced && usage?.stage === "prepared" && <p className="context-note">A source-linked compaction is ready for later requests.</p>}
      {advanced && usage && usage.omitted > 0 && <p className="context-note">{usage.omitted} older messages are outside this request’s context budget. They remain in history.</p>}
      <form className="composer" onSubmit={(event) => void submit(event)}>
        <ToolComposer enabled={advanced} session={selected} inputRef={input} label={agent ? "Describe your task" : "Message Continuum"} value={draft}
          onChange={setDraft} placeholder={agent ? "Describe what you want to build…" : "Message Continuum…"} onSubmit={() => void submit()} />
        <div className="composer-tools">
          {advanced && <button type="button" className="soft-button" onClick={models}><Layers3 size={15} /> {canSend ? "Change model" : "Choose a model"} <ChevronDown size={12} /></button>}
          {!agent && voiceEnabled && <button ref={voiceTrigger} type="button" className="soft-button" aria-expanded={showVoice} onClick={() => setShowVoice(!showVoice)}><Mic size={15} /> Voice Mode</button>}
          {messages.some((message) => message.role === "user") && <button type="button" className="soft-button" disabled={!!active || !canSend} onClick={() => void send(null)}>
            <History size={14} /> Regenerate
          </button>}
          <div className="spacer" />
          {visibleStream ? <button className="send" type="button" title="Stop generation" aria-label="Stop generation" disabled={!visibleStream.cancellable} onClick={stop}><Square size={15} fill="currentColor" /></button>
            : <button className="send" aria-label="Send message" title="Send message" disabled={!!active || !draft.trim()}><ArrowUp size={19} /></button>}
        </div>
      </form>
      <div className="composer-foot">
        <span>{modelIssue ?? <><kbd>↵</kbd> Send <span className="dot-separator">·</span> <kbd>Shift ↵</kbd> New line</>}</span>
        {messages.length > 0 && <button type="button" className="icon" title="Scroll to latest" onClick={() => { follow.current = true; scroll.current?.scrollTo({ top: scroll.current.scrollHeight, behavior: window.matchMedia("(prefers-reduced-motion: reduce)").matches ? "instant" : "smooth" }); }}><ArrowDown size={14} /></button>}
        <span>{agent ? "Agent · Conversation" : "Chat"}</span>
      </div>
    </div>
  </section>;
}

function MessageCard({ role, text, status, model, diagnostic, visual }: Pick<Message, "role" | "status" | "model"> & { text: string; diagnostic?: string | null; visual?: boolean }) {
  if (role === "user") return <div className="message-user"><div>{text}</div></div>;
  return <article className="message-assistant">
    <div className="message-author"><img src={mark} alt="" /><strong>Continuum</strong>{model && <span>{model}</span>}</div>
    {text && <Suspense fallback={<p className="whitespace-pre-wrap break-words text-sm">{text}</p>}><MarkdownBody text={text} visual={visual && status === "complete"} /></Suspense>}
    {status === "streaming" && <span className="streaming"><i className="pulse" />{text ? "Generating" : "Waiting for model…"}</span>}
    {diagnostic && <p className="error-text" role="status">{diagnostic}</p>}
    {!diagnostic && !["complete", "streaming"].includes(status) && <span className="streaming"><CircleHelp size={13} />{status}</span>}
  </article>;
}

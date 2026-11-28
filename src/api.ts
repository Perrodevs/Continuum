import { Channel, invoke } from "@tauri-apps/api/core";

export type Mode = "chat" | "agent";
export type Provider = "lm_studio" | "ollama" | "compatible";
export const providers = { lm_studio: "LM Studio", ollama: "Ollama", compatible: "OpenAI-compatible" } as const;
export type ModelConfig = { provider: Provider; model: string; context_limit: number; endpoint?: string | null; output_limit?: number | null };
export type Conversation = { id: number; title: string; mode: Mode; workspace_id: number | null; system_prompt: string };
export type Message = { id: number; role: "user" | "assistant"; content: string; status: string; model: string | null; provider: Provider | null; created_at: string; reply_to: number | null; diagnostic: string | null };
export type Usage = { estimated: number; limit: number; omitted: number; system: number; personality?: number; personality_omitted?: boolean; conversation: number; memories: number; tasks: number; summary: number; reserved: number; pressure: number; before_compaction?: number; usable?: number; semantic_fallback: boolean; count_kind?: "estimated" | "model_specific" | "mixed"; stage: "normal" | "warning" | "prepared" | "compacted" | "fallback" | "review" };
export type Thresholds = { warn: number; prepare: number; compact: number; automatic: boolean };
export type ModelMetadata = { maximum: number | null; loaded_context: number | null; tools: boolean | null; family?: string | null; vocabulary_size?: number | null };
export type ContextRun = { message_id: number; model: string; provider: Provider; created_at: string; usage: Usage; input_tokens: number | null; output_tokens: number | null; estimated_output: number | null; memory_refs: { id: number; checksum: string; pinned: boolean; method?: "pin" | "fts" | "semantic" }[]; compaction_id: number | null };
export type Compaction = { id: number; version: number; created_at: string; summary: { excerpts: { message_id: number; role: string; section: string; text: string }[]; tasks: Task[]; manual?: boolean; agent?: { objective:string; stage:string; checkpoint:number|null; requirements?:{files:string[];commands:RuntimeCommand[]}; tasks:{id:number;title:string;verified:boolean}[] } } | null };
export type Task = { id: number; title: string; done: boolean; updated_at: string };
export type Fingerprint = { available: boolean; git_head: string | null; git_index: string | null; files: { path: string; sha256: string | null }[] };
export type CheckpointReview = { snapshot: { workspace: number | null; session: number | null; operation: string; tasks: Task[]; memory_ids: number[]; workspace_state: Fingerprint | null }; current: Fingerprint | null; state: "unverified" | "changed" | "matches" | "no_workspace" };
export type Incident = { message_id: number; session: number; checkpoint_id: number | null };
export type Backup = { name: string; kind: string; created_unix: number; bytes: number; schema?: number | null; checksum?: string | null };
export type BackupPolicy = { interval_hours: number; keep: number };
export type MemoryNotice = { outcome: "updated" | "superseded" | "matched" | "suggested" | "deleted" | "failed" | "blocked" | "ambiguous" | "unavailable"; receipt: string | null; memory_id: number | null };
export type MemoryReceipt = { id: string; conversation_id: number | null; message_id: number | null; kind: string; origin: string; created_at: string };
export type StreamEvent = { type: "preparing" } | { type: "memory"; notice: MemoryNotice } | { type: "started"; assistant_id: number; usage: Usage } | { type: "text"; assistant_id: number; text: string };
export type Workspace = { id: number; root: string; name: string; read_enabled: boolean };
export type Entry = { name: string; directory: boolean };
export type MemoryDetails = { category: string; importance: number; verification: string; topic: string; source: string; related: number[] };
export type Memory = MemoryDetails & { id: number; workspace_id: number | null; body: string; pinned: boolean; provenance: string; updated_at: string; created_at: string; conflicts: number[]; recall_enabled: boolean; user_statement: boolean };
export type Checkpoint = { id: number; conversation_id: number | null; message_id: number | null; label: string; created_at: string; snapshot: string | null; integrity: boolean };
export type Audit = { id: number; workspace_id: number | null; operation: string; outcome: string; created_at: string };
export type Status = { memory_count: number; latest_checkpoint: string | null; include_pins: boolean; retrieve_memory: boolean };

export type IntegrityReport = {
  check: string; checked_unix: number; sqlite_ok: boolean; fts_ok?: boolean | null; schema?: number; schema_ok?: boolean;
  foreign_key_errors?: number; memory_records?: number; invalid_memory?: number; cross_scope_links?: number;
  invalid_references?: number; historical_references?: number; invalid_checkpoints?: number; invalid_compactions?: number;
  unfinished_operations?: number; interrupted_operations?: number; counted_requests?: number; average_absolute_delta?: number | null;
};
export type StorageState = { available: boolean; reason: string | null; backup_count: number };
export type JournalEntry = { id: string; operation: string; state: string; workspace_id: number | null; session_id: number | null;
  created_at: string; started_at: string | null; completed_at: string | null; checkpoint_id: number | null;
  effect_verified: boolean; permission: string; result_code: string | null; error_code: string | null };
export type MemoryRevision = { id: number; body: string; source: string; provenance: string; verification: string; pinned: boolean; archived_at: string };

export type AgentProposal = { id: number; kind: "file" | "directory" | "command"; path: string; reason: string; digest: string; state: string;
  before_hash: string | null; after_hash: string | null; observed_hash: string | null; diff: string | null; before: string | null; after: string | null; checkpoint_id: number | null };
export type AgentChangeSet = { id: number; digest: string; state: string; members: { proposal_id: number; phase: string }[] };
export type GroupObservation = { proposal_id: number; path: string; observed: string; can_reverse: boolean; stage_hint: string | null };
export type AgentTaskDraft = { title: string; criterion: string; priority: number; parent_id: number | null; proposal_id: number | null; dependencies: number[] };
export type AgentTask = Omit<AgentTaskDraft, "dependencies"> & { id: number; dependencies: number[]; blockers: number[]; state: string; evidence_journal_id: string | null; verification_status: string | null };
export type CommandInputs = {fingerprint: string; total_bytes: number; files: {path: string; bytes: number; sha256: string}[]};
export type SandboxLimits = {memory_mib:number; cpus:number; disk_mib:number; timeout_seconds:number; output_kib:number};
export type SandboxSnapshot = {id:string; command_proposal:number; file_count:number; total_bytes:number; input_fingerprint:string; policy_digest:string};
export type SandboxStatus = {lifecycle:"setup_required"|"unavailable"; backend:string|null; verification:string; network_policy:string; concurrency_limit:number; limits:SandboxLimits; snapshot:SandboxSnapshot|null};
export type RuntimeProfile = {id:string; language:string; version:string; min_memory_mib:number; operations:string[]; dependency:string; available:boolean; enabled:boolean; storage_bytes:number;last_success:string|null};
export type RuntimeStatus = {profiles:RuntimeProfile[]; available:boolean; active:string|null; guest:string; backend:string; network:string; detail:string};
type RuntimeCommand = {executable:string; args:string[]; working_directory:string};
export type RuntimePreview = {binding:string; command:RuntimeCommand; snapshot:string; fingerprint:string; limits:SandboxLimits; purpose:string; backend:string; network:string; profile:string; expected_tests:number|null};
export type RuntimeRecord = {id:string; snapshot:string; command:RuntimeCommand; state:string; duration_ms:number|null; exit_code:number|null; stdout:string; stderr:string; truncated:boolean; verified:boolean; cleanup:string; started_at:string|null; finished_at:string|null; journal_id:string|null; diagnostic:string|null; profile:string; expected_tests:number|null; observed_tests:number|null};
export type ExecutionBackends = { can_execute: boolean; host_platform: string; architecture: string; reason: string; candidates: {name: string; availability: string; note: string}[] };
export type SourceRef = {path:string; start_line:number; end_line:number; sha256:string};
type PlanBudget = {window:number; output_reserved:number; safety_margin:number; estimated_input:number; count_kind:string; categories:Record<string,number>};
export type PlanningAttempt = {
  number:number; request_id:string; stage:string; duration_ms:number|null; error:string|null;
  details:{termination?:string|null;reasoning_reported?:number|null;dependencies?:{path:string;sha256:string;modules:string[];estimated_tokens:number}[];requirements?:{files:string[];commands:RuntimeCommand[]}; outline?:{summary:string;steps:{title:string;criteria:string}[]}; configured_window:number; native_reads:boolean;
    budget:PlanBudget|null; inspection_budget:PlanBudget|null;
    sources:SourceRef[]; memory_refs:[number,string][]; tool_results:{tool:string;bytes:number;included:boolean}[];
    stale_sources:number; reused_sources:number; input_reported:number|null; output_reported:number|null;
    compaction_id?:number|null; history_before?:number;history_used?:number;compaction_deferred?:boolean; context_ms:number|null; retrieval_ms:number|null; provider_requests:number};
};
export type VerificationReport = {
  status: string; review_ready: boolean;
  checks: {
    title: string; required: boolean; status: string; diagnostics: string[];
    command: { executable: string; args: string[]; working_directory: string } | null;
    evidence: {
      id: string; approval: string; journal: string | null; checkpoint: number | null;
      duration_ms: number | null; finished_at: string | null; exit_code: number | null; artifacts: string[];
      receipt: { toolchain: string; runtime: string; guest: string; manifest: { files: {path: string; sha256: string}[] } } | null;
    } | null;
    review: {note: string; journal: string; checkpoint: number} | null;
  }[];
};
export type AgentRun = { diagnostics:{id:string;execution:string;observed:string;location:{file:string;sha256:string;line:number;column:number;code:string}|null}[]; retry_usage:{limits:{planning:number;schema:number;substantive:number;requests:number};planning:number;schema:number;preflight:number;diagnostic:number;requests:number}; id:number; session_id:number; workspace_id:number; objective:string; mode:"plan"|"act"; state:string;
  model:string; provider:string; iteration:number; max_iterations:number; plan:{summary:string;precision_edits?:{path:string;expected:string;version:number;edits:Record<string, string|number>[]}[];steps:{title:string;criteria:string}[]} | null; error:string|null; checkpoint_id:number|null; can_write:boolean; proposals:AgentProposal[]; change_sets:AgentChangeSet[]; tasks:AgentTask[]; attempts:PlanningAttempt[]; planning_recoverable:boolean; verification: VerificationReport | null };
export const api = {
  agentPlan: (session:number, objective:{text:string;max_operations:number;timeout_seconds:number;native_reads:boolean;corrections:number;previous_run:number|null;max_iterations:number},config:ModelConfig) => invoke<number>("agent_plan",{session,objective,config}),
  agentRuns: (session:number)=>invoke<AgentRun[]>("agent_runs",{session}),
  agentMode: (run:number,mode:"plan"|"act")=>invoke("agent_mode",{run,mode}),
  agentControl: (run:number,action:"pause"|"resume"|"cancel")=>invoke("agent_control",{run,action}),
  agentGrant: (workspace:number,enabled:boolean,confirmed:boolean)=>invoke("agent_write_grant",{workspace,enabled,confirmed}),
  agentDecide: (id:number,digest:string,decision:"approve"|"reject"|"request_changes")=>invoke("agent_decide",{id,digest,decision}),
  agentApply: (id:number,digest:string)=>invoke("agent_apply",{id,digest}),
  agentPreview: (id:number)=>invoke<AgentProposal>("agent_preview",{id}),
  agentInspect: (id:number,markVerified:boolean)=>invoke<string>("agent_inspect",{id,markVerified}),
  agentRevert: (id:number)=>invoke<number>("agent_revert",{id}),
  agentSaveEvidence: (id:number)=>invoke("agent_save_evidence",{id,confirmed:true}),
  agentCommandInputs: (id:number,digest:string,paths:string[])=>invoke<CommandInputs>("agent_command_inputs",{id,digest,paths}),
  runtimeSetProfile: (id:string,enabled:boolean)=>invoke<void>("runtime_set_profile",{id,enabled}),
  runtimeStatus: () => invoke<RuntimeStatus>("runtime_status"),
  runtimePreview: (snapshot:string,expected:number|null) => invoke<RuntimePreview>("runtime_preview",{snapshot,expected}),
  runtimeApprove: (snapshot:string,binding:string,expected:number|null) => invoke<string>("runtime_approve",{snapshot,binding,expected}),
  runtimeStart: (id:string) => invoke<void>("runtime_start",{id}),
  runtimeCancel: (id:string) => invoke<void>("runtime_cancel",{id}),
  runtimeSaveEvidence: (id:string) => invoke<void>("runtime_save_evidence",{id}),
  runtimeRecommend: (workspace:number) => invoke<{project:string;profile:string|null;indicators:string[]}[]>("runtime_recommend",{workspace}),
  runtimeArtifactReview: (id:string,format:string) => invoke<{path:string;hash:string;binding:string;diff:string}>("runtime_artifact_review",{id,format}),
  runtimeArtifactPublish: (id:string,format:string,binding:string) => invoke<string>("runtime_artifact_publish",{id,format,binding}),
  runtimeHistory: (session:number) => invoke<RuntimeRecord[]>("runtime_history",{session}),
  sandboxStatus: () => invoke<SandboxStatus>("sandbox_status"),
  sandboxLimits: (limits:SandboxLimits) => invoke("sandbox_limits",{limits}),
  sandboxPrepare: (request:{proposal:number;proposal_digest:string;reviewed_fingerprint:string;paths:string[]}) => invoke<SandboxSnapshot>("sandbox_prepare",{request}),
  sandboxDiscard: (id:string) => invoke("sandbox_discard",{id}),
  executionBackends: () => invoke<ExecutionBackends>("execution_backends"),
  agentGroupApprove: (run: number, members: [number, string][]) => invoke<number>("agent_group_approve", {run, members}),
  agentGroupApply: (id: number, digest: string) => invoke("agent_group_apply", {id, digest}),
  agentGroupInspect: (id: number, acknowledge: boolean) => invoke<GroupObservation[]>("agent_group_inspect", {id, acknowledge}),
  agentTaskCreate: (run: number, draft: AgentTaskDraft) => invoke<number>("agent_task_create", {run, draft}),
  agentVerificationReview: (run: number, observation: string, survivedMutation = false) => invoke("agent_verification_review", {run, observation, survivedMutation}),
  agentTaskVerify: (id: number) => invoke("agent_task_verify", {id}),
  agentRegistry: ()=>invoke<unknown>("agent_registry"),
  agentRead: (session:number,name:string,args:Record<string,string|number>)=>invoke<unknown>("agent_read_tool",{session,name,args}),
  storageState: () => invoke<StorageState>("recovery_status"),
  recoverPrimary: (name: string | null) => invoke("recover_primary", { name, confirmed: true }),
  latestVerifiedBackup: () => invoke<string | null>("latest_verified_backup"),
  health: (full: boolean) => invoke<IntegrityReport>("health_report", { full }),
  lastIntegrity: () => invoke<IntegrityReport | null>("last_integrity"),
  integrityInterval: () => invoke<number>("integrity_interval"),
  setIntegrityInterval: (hours: number) => invoke("set_integrity_interval", { hours }),
  exportDiagnostics: () => invoke<string>("export_diagnostics"),
  journal: () => invoke<JournalEntry[]>("operation_journal"),
  revisions: (scope: number | null, id: number) => invoke<MemoryRevision[]>("memory_revisions", { scope, id }),
  tokenizerStatus: (config: ModelConfig) => invoke<string>("tokenizer_status", { config }),
  importTokenizer: (config: ModelConfig, path: string) => invoke("import_tokenizer", { config, path }),
  clearTokenizer: (config: ModelConfig) => invoke("clear_tokenizer", { config, confirmed: true }),
  previewContext: (config: ModelConfig, session: number) => invoke<Usage | null>("preview_context", { config, session }),
  conversations: () => invoke<Conversation[]>("conversations"),
  newConversation: (mode: Mode, workspace: number | null) => invoke<number>("new_conversation", { mode, workspace }),
  messages: (id: number) => invoke<Message[]>("messages", { id }),
  editConversation: (id: number, title: string, system: string) => invoke("edit_conversation", { id, title, system }),
  deleteConversation: (id: number) => invoke("delete_conversation", { id, confirmed: true }),
  modelConfig: () => invoke<ModelConfig>("model_config"),
  saveConfig: (config: ModelConfig, conversation: number | null) => invoke("save_config", { config, conversation }),
  metadata: (config: ModelConfig) => invoke<ModelMetadata>("model_metadata", { config }),
  discoverModels: (provider: Provider, endpoint?: string | null) => invoke<string[]>("discover_models", { provider, endpoint }),
  generate: (id: number, input: string | null, config: ModelConfig, onEvent: (event: StreamEvent) => void) => {
    const events = new Channel<StreamEvent>(onEvent);
    return invoke<string>("generate", { id, input, config, events });
  },
  stop: (id: number) => invoke("stop", { id }),
  workspaces: () => invoke<Workspace[]>("workspaces"),
  addWorkspace: (path: string) => invoke<number>("add_workspace", { path }),
  setRead: (id: number, enabled: boolean) => invoke("set_workspace_read", { id, enabled }),
  entries: (id: number, path: string) => invoke<Entry[]>("workspace_entries", { id, path }),
  readFile: (id: number, path: string) => invoke<string>("workspace_read", { id, path }),
  audit: () => invoke<Audit[]>("audit"),
  canHandleMemoryRequest: (text: string) => invoke<boolean>("can_handle_memory_request", { text }),
  automaticMemory: () => invoke<boolean>("automatic_memory_enabled"),
  setAutomaticMemory: (enabled: boolean) => invoke<void>("set_automatic_memory", { enabled }),
  memoryReceipts: (id: number) => invoke<MemoryReceipt[]>("memory_receipts", { id }),
  setMemoryRecall: (scope: number | null, id: number, allowed: boolean) => invoke<void>("set_memory_recall", { scope, id, allowed }),
  memories: (scope: number | null, search: string) => invoke<Memory[]>("memory_records", { scope, search }),
  saveMemory: (scope: number | null, id: number | null, body: string, pinned: boolean, details: MemoryDetails) =>
    invoke("save_memory", { scope, id, body, pinned, details }),
  deleteMemory: (scope: number | null, id: number) => invoke("delete_memory", { scope, id, confirmed: true }),
  checkpoints: () => invoke<Checkpoint[]>("checkpoints"),
  addCheckpoint: (conversation: number | null, label: string) => invoke("add_checkpoint", { conversation, label }),
  status: () => invoke<Status>("app_status"),
  setPins: (enabled: boolean) => invoke("set_include_pins", { enabled }),
  verify: () => invoke<string>("verify_database"),
  backup: () => invoke<string>("backup_database"),
  backupHistory: () => invoke<Backup[]>("backup_history"),
  backupPolicy: () => invoke<BackupPolicy>("backup_policy"),
  saveBackupPolicy: (policy: BackupPolicy) => invoke("set_backup_policy", { policy }),
  validateBackup: (name: string) => invoke("validate_backup", { name }),
  restoreBackup: (name: string) => invoke<string>("restore_backup", { name, confirmed: true }),
  exportProject: (scope: number) => invoke<string>("export_project", { scope, confirmed: true }),
  importProject: (scope: number, path: string) => invoke<number>("import_project", { scope, path }),
  retention: (scope: number | null, days: number, confirmed: boolean) => invoke<number>("memory_retention", { scope, days, confirmed }),
  embeddingModel: () => invoke<string>("embedding_model"),
  saveEmbeddingModel: (model: string) => invoke("set_embedding_model", { model }),
  setRetrieval: (enabled: boolean) => invoke("set_retrieval", { enabled }),
  contextRuns: (session: number) => invoke<ContextRun[]>("context_runs", { session }),
  compactContext: (session:number) => invoke<Compaction[]>("compact_context",{session}),
  compactions: (session: number) => invoke<Compaction[]>("compaction_history", { session }),
  thresholds: () => invoke<Thresholds>("get_thresholds"),
  saveThresholds: (thresholds: Thresholds) => invoke("set_thresholds", { thresholds }),
  focusedSession: () => invoke<number | null>("focused_session"),
  focusSession: (session: number | null) => invoke("focus_session", { session }),
  tasks: (session: number) => invoke<Task[]>("list_tasks", { session }),
  saveTask: (session: number, id: number | null, title: string, done: boolean) => invoke("save_task", { session, id, title, done }),
  trackedFiles: (session: number) => invoke<string[]>("tracked_files", { session }),
  track: (session: number, paths: string[]) => invoke("track_files", { session, paths }),
  incidents: () => invoke<Incident[]>("recovery_incidents"),
  dismissRecovery: (message: number) => invoke("dismiss_recovery", { message }),
  reviewCheckpoint: (id: number) => invoke<CheckpointReview>("review_checkpoint", { id }),
  restoreCheckpoint: (id: number) => invoke<number>("restore_checkpoint", { id, confirmed: true }),
  deleteCheckpoint: (id: number) => invoke("delete_checkpoint", { id, confirmed: true }),
};

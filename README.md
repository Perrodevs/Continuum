<p align="center"><img src="src/mark.svg" width="96" alt="Continuum infinity mark"></p>

# Continuum

**Persistent Intelligence** · PoshoDEV · **1.0.0 · Apple Silicon source build**

Chat can display step-by-step visual explanations. Try the built-in example, or ask a local model for an animated diagram. Export the verified scene structure as source for Motion Canvas or Manim. [Visual explanations and upstream projects](docs/VISUAL_EXPLANATIONS.md)

The optional Telegram companion can report basic Chat status and request cancellation from one paired private account. It starts disconnected. Live Telegram setup and delivery still need operator validation. [Telegram companion](docs/TELEGRAM_COMPANION.md)

Lexicon adds four local animated ASCII shapes. Presence reflects actual Chat, Voice and approved Agent activity. The title-bar display and animation can be configured in Settings, and the visual respects system reduced motion. [Lexicon](docs/LEXICON_ENGINE.md) · [Presence](docs/PRESENCE_ENGINE.md)

Voice Mode is temporarily hidden in the desktop interface. The local dictation and playback implementation and saved preferences are retained. Set `voiceModeAvailable` to `true` in `src/featureAvailability.ts` and rebuild to restore the desktop controls. [Voice Engine](docs/VOICE_ENGINE.md) · [Audio privacy](docs/AUDIO_PRIVACY.md)

Automatic Memory supports bilingual remember and forget requests, private scoped recall, explicit persistence receipts and opt-in extraction of durable facts. Model-assisted suggestions require review and SQLite remains authoritative. [Automatic Memory](docs/AUTOMATIC_MEMORY_ENGINE.md) · [Privacy](docs/MEMORY_PRIVACY.md)

Personality Studio gives Chat and Agent conversations five presets, adjustable communication traits, custom profiles and local model previews. Use global, project or conversation preferences without changing approvals, model routing or verification. [Personality Studio](docs/PERSONALITY_STUDIO.md)

AutoCompact keeps long Chat and Agent sessions usable by rebuilding a bounded context from versioned snapshots and original records. Agent snapshots retain explicit requirements and execution evidence for inspection. Genesis 003 verified one supervised contribution with Qwen3.5 9B at 8,192 tokens. Continuum supplied context, validation, and the approval workflow, while the model generated the test. [AutoCompact](docs/AUTO_COMPACT.md) · [Genesis 003](docs/genesis/EXPERIMENT_003.md)


Continuum is a local-first desktop AI client and coding agent for macOS. It keeps conversations, project memory, plans and execution evidence on disk so work can survive a model switch or application restart.

Verification Engine requires machine evidence for every mandatory check on the current files. Genesis 004 demonstrated that runtime success can coexist with TypeScript errors. [Verification Engine](docs/VERIFICATION_ENGINE.md) · [Genesis 004](docs/genesis/EXPERIMENT_004.md)

When a strict TypeScript task proposes imports, the planner checks their paths against the workspace before review. It also reserves correction capacity for evidence from the compiler or tests. [Adaptive correction](docs/ADAPTIVE_CORRECTION.md) · [Diagnostic intelligence](docs/DIAGNOSTIC_INTELLIGENCE.md)

Focused validation adds local Node declaration discovery and measured output reservation for TypeScript corrections. Genesis 008 reproduced a compiler error and detected missing declaration links. Both supervised tasks fell short of acceptance. [Context intelligence](docs/CONTEXT_INTELLIGENCE.md) · [Genesis 008](docs/genesis/EXPERIMENT_008.md)

0.9.5 makes local MCP discovery and approval history easier to inspect. The Plugin Manager reports excluded definitions. The Tool Inspector shows when a review expires or a catalog change revokes it. [Integration validation](docs/INTEGRATION_FOUNDATION_095.md) · [Installation](docs/INSTALLATION.md) · [Release readiness](docs/RELEASE_READINESS.md)

New users start in **Simple** with Chat, history, Memory Core and a guided welcome. The Setup Wizard explains how to choose an app like LM Studio or Ollama, connect its local server, select a model and set memory preferences. Open **System Health** from the server status to check the model connection and local storage. **Advanced** reveals Agent, project folders, verification and an expandable Developer tools group, using the same history and storage. [Setup guide](docs/SETUP_EXPERIENCE_PLAN.md) · [System Health](docs/SYSTEM_HEALTH.md)

0.8.3 tightens audio shutdown, workspace memory isolation and background Terminal activity. Native microphone validation uses a separately signed app and a disposable profile. [Validation evidence](docs/NATIVE_VALIDATION_083.md) · [Setup implementation plan](docs/SETUP_EXPERIENCE_PLAN.md)

## Verified capabilities

| Area | Capability |
| --- | --- |
| Chat | Streaming, cancellation, regeneration, persistent conversations and local model selection. |
| Agent | Scoped workspace inspection, source excerpts, persistent planning, diff review, individually approved changes and task evidence. |
| Execution | Offline Alpine ARM64 through Apple Virtualization.framework. Python, JavaScript and TypeScript command profiles validate the exact approved command and selected inputs. |
| Integrations | Plugin Manager, connected local Streamable HTTP MCP tools, @mentions, exact approvals and tool history. |
| Persistence | SQLite, project-scoped memory, full-text search, checkpoints, recovery review and verified backup restoration. |

Structured planning is still experimental. Models can return incorrect changes or fail validation. The supervisor must review each proposal and its actual results. Generic MCP OAuth, arbitrary stdio servers and Rust guest execution are unavailable.

## Architecture

```mermaid
flowchart LR
    UI["Tauri + React desktop"] --> Host["Rust coordinator"]
    Host --> Model["Local model provider"]
    Host --> DB["SQLite memory, plans and journal"]
    Host --> Registry["Tool registry and exact review"]
    Registry --> MCP["Loopback MCP or bundled reference"]
    Registry --> DB
    Host --> Review["Workspace and approval policy"]
    Review --> Guest["Offline ARM64 guest"]
    Guest --> DB
```

The model suggests changes. The host validates scope, binds each approval to exact inputs, and records execution evidence. The guest receives a disposable input copy with networking disabled. Restart keeps the journal and routes uncertain effects to review. [Architecture](ARCHITECTURE.md) · [Security](docs/SECURITY.md) · [Planning reliability](docs/PLANNING_RELIABILITY.md)

## Developer tools and MCP

Open **Plugin Manager** to connect the bundled reference or an already-running local MCP server such as `http://127.0.0.1:8765/mcp`. Use `@` in the Chat or Agent composer to prioritize an available tool. Straightforward workspace and memory requests are ranked without a mention. Review and approve the exact arguments in **Tool Inspector** before invocation. External output is displayed as inert text and never becomes a model instruction. [Setup](docs/PLUGIN_MANAGER.md) · [Tool lifecycle diagram](docs/TOOL_ARCHITECTURE.md) · [MCP compatibility](docs/MCP_INTEGRATION.md) · [Tool security](docs/TOOL_SECURITY.md)

![Plugin Manager connected to Continuum Reference in the native validation profile](docs/images/tool-validation-001.jpg)

Connected Intelligence adds macOS Keychain storage, repository-scoped GitHub reads, a bundled stdio fixture, bounded catalog ranking and revocable session read grants. GitHub authorization is user initiated. The real private-account test remains pending. [GitHub setup](docs/GITHUB_INTEGRATION.md) · [Validation 002](docs/TOOL_INTELLIGENCE_VALIDATION_002.md)

## Advanced Intelligence

Goal Mode runs Architect, Developer, Tester and Reviewer sequentially on an already loaded local model. It preserves a bounded objective, scoped source evidence and each structured handoff in SQLite. The user drives stage advancement and independent review. Coding actions still use Agent Core approvals and the offline guest. [Architecture](docs/ADVANCED_INTELLIGENCE.md) · [Validation 001](docs/ADVANCED_INTELLIGENCE_VALIDATION_001.md)

## Genesis Benchmark

The fixed v1 suite contains 30 synthetic tasks across JavaScript, TypeScript and Python, with five reserved for evaluation. The benchmark compares literal anchors with hash-bound corrections using independently reviewed file changes and mandatory checks in the existing offline guest. The desktop inspector displays recorded checkpoints and can export the JSON evidence. [Run the benchmark](docs/GENESIS_BENCHMARK.md) · [A/B evidence](docs/SURGICAL_EDIT_COMPARISON.md)

## Adaptive Model Intelligence

The v1.1 coding suite qualifies every replacement holdout evaluator using exact offline diagnostics, repeated reference verification and semantic negative controls. A separate routing profile measures intent classification and structured output. The Intelligence Inspector reports recorded results, local capacity and role decisions. Read-only Goal roles preserve canonical context and independent evidence. [Architecture and qualification](docs/ADAPTIVE_MODEL_INTELLIGENCE.md) · [Matched comparison](docs/SURGICAL_EDIT_COMPARISON.md)

## Develop on macOS

Install Xcode command-line tools, stable Rust, and Node.js 22.12+ on the 22.x line. Start LM Studio's local server or Ollama with a chat-capable model. In Continuum, select a provider and set a context limit the loaded model supports. The initial context setting is 8,192 tokens.

```sh
npm ci
npm run tauri dev
npm test
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm run tauri -- build --bundles app
```

The 1.0.0 app is built locally from source on Apple Silicon. Guest execution requires the verified runtime artifacts documented in [Sandbox setup](docs/SANDBOX_SETUP.md). Prebuilt downloads remain outside this release. Local database and backup files under `~/Library/Application Support/dev.posho.continuum/` belong outside Git. [1.0.0 validation](docs/PRODUCTION_PREFLIGHT.md#100-stable-source-build)

## Project Genesis

Genesis tests whether Continuum can make a supervised contribution in a disposable clone. [Experiment 001](docs/genesis/EXPERIMENT_001.md) exposed context allocation and path-filter failures. [Experiment 002](docs/genesis/EXPERIMENT_002.md) reached schema validation but failed when the model omitted a required command. [Experiment 003](docs/genesis/EXPERIMENT_003.md) completed a supervised contribution with two passing tests in the offline guest. The contribution stays in the experiment clone.

![Continuum reviews an offline TypeScript command in a disposable workspace](docs/images/genesis-003-terminal.jpg)

[Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md) · [Testing](docs/TESTING.md) · [Agent benchmarks](docs/AGENT_BENCHMARKS.md)

Structured corrections use hash-bound source anchors and produce a reviewable diff before individual approval. [Precision editing](docs/PRECISION_EDITING.md) · [Source inspection](docs/SOURCE_INTELLIGENCE.md)

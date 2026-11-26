# Continuum

**Persistent Intelligence** · PoshoDEV · **0.3.2 Alpha · Sandbox Engine**

Continuum is a local-first desktop AI client. It keeps original conversations and project knowledge in SQLite so that a session can continue across app restarts and model changes.

## Run on macOS

Install the Xcode command-line tools, Node.js (22.12+ on the Node 22 line), and a current stable Rust toolchain. Start LM Studio’s local server (with the native v1 discovery API) on port 1234 or Ollama on port 11434. The provider must have a chat-capable model available.

```sh
npm ci
npm run tauri dev
```

Open **Models**, select a provider and model, set the context limit supported by your model, and click **Save model**. Open **Chat** or **Agent** to start a session. Use its top-right menu to rename it or set a custom system prompt.

To build a local macOS app:

```sh
npm run tauri -- build --bundles app
open src-tauri/target/release/bundle/macos/Continuum.app
```

This bundle is intended for local use. Distribution signing and notarization are future work. See the [testing guide](docs/TESTING.md) for verification commands.

## What’s in the Alpha

- Persistent chat with LM Studio, Ollama and local unauthenticated OpenAI-compatible endpoints. Model discovery, streaming, cancellation, regeneration and per-session system prompts.
- Agent Plan and Act with durable checklists and individually approved file changes. Tracked file and supported Git fingerprints are available for checkpoint review.
- Structured personal and project memory, FTS5, optional local embeddings and user-approved pins. The Context Inspector shows memory inclusions and estimated/provider-reported token usage.
- Versioned extractive compactions retain original evidence. Startup identifies interrupted sessions and offers review or verified reopen.
- Manual and automatic SQLite backup, validated restoration with a safety backup, and workspace memory import/export.

Act, tool execution, remote authentication, attachments and MCP remain on the [roadmap](ROADMAP.md).

On macOS, the database and its backups live under `~/Library/Application Support/dev.posho.continuum/`. Keep that directory out of source control.

[Architecture](ARCHITECTURE.md) · [Current project state](PROJECT_STATE.md) · [Security](docs/SECURITY.md) · [Memory architecture](docs/MEMORY_ARCHITECTURE.md)

## Memory Integrity

Open **Diagnostics** for the latest database check, model-tokenizer status, backup verification and the operation journal. Models can import a matching `tokenizer.json`. When the primary database is unavailable, the native app opens a recovery screen with a verified backup selector and explicit replacement controls. [Tokenizer Engine](docs/TOKENIZER_ENGINE.md) · [Database Integrity](docs/DATABASE_INTEGRITY.md)

## Agent Core

Register a project folder, grant read access and open a workspace-bound Agent session. Choose a local model and enter an objective. Plan reads a bounded project snapshot and produces a structured plan and individual proposals. To apply one, enable file changes for the workspace, switch the run to Act, review the diff, and approve and apply that exact proposal.

The Terminal shows command proposals and the offline Alpine execution path described under Runtime Integration. See [Agent Core](docs/AGENT_CORE.md) and [model compatibility](docs/MODEL_COMPATIBILITY.md).

## Execution Engine Alpha

Review and approve coordinated file changes in Agent Mode. Use task dependencies to keep downstream changes blocked until the required file evidence is verified. Diagnostics shows the bundled Apple Virtualization runtime and alternative execution candidates. See [Execution Engine](docs/EXECUTION_ENGINE.md) and [recovery](docs/AGENT_RECOVERY.md).

## Command input review

For a blocked command in Agent → Terminal, enter the exact workspace-relative input paths you want to review. Continuum shows the file sizes and hashes and lets you recheck whether the input fingerprint changed. See [Execution Engine](docs/EXECUTION_ENGINE.md) and [pending user actions](PENDING_USER_ACTIONS.md).

## Sandbox Engine Alpha

Diagnostics shows sandbox setup and input-copy status. Terminal can prepare one in-memory copy of reviewed workspace inputs. The fixed offline Python test profile requires exact approval and passes an isolation check before every workload. See the [Sandbox Engine](docs/SANDBOX_ENGINE.md) and [setup requirements](docs/SANDBOX_SETUP.md).

## Runtime Integration

The local macOS arm64 build can run an individually approved Python unittest command in a disposable offline Alpine guest. The Rust integration suite verified the guest workflow. Native WebView interaction and artifact export are outstanding. See [Runtime Integration](docs/RUNTIME_INTEGRATION.md).

## Runtime Expansion

The offline guest now supports Python tests and syntax checks, JavaScript syntax and Node tests, and targeted TypeScript checking and tests. Terminal can review and create a new text report. [Runtime Expansion](docs/RUNTIME_EXPANSION.md)

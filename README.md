<p align="center">
  <img src="src/mark.svg" width="84" alt="Continuum infinity mark">
</p>

<h1 align="center">Continuum</h1>

<p align="center"><strong>Persistent Intelligence.</strong></p>
<p align="center">A local AI workspace for macOS that remembers your conversations and lets you review every change your coding agent makes.</p>

<p align="center">
  <strong>1.0.0</strong> · Apple Silicon · Built from source · By PoshoDEV
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#what-you-can-do">Features</a> ·
  <a href="#how-it-works">Architecture</a> ·
  <a href="#verification">Validation</a> ·
  <a href="https://github.com/Perrodevs/Continuum/releases/tag/v1.0.0">Release 1.0.0</a>
</p>

![Continuum 1.0 on macOS showing the Chat workspace and its built-in visual guide to local AI](docs/images/continuum-1.0-chat.jpg)

## What you can do

| Feature | What it does |
| --- | --- |
| **Chat with models on your Mac** | Connect LM Studio, Ollama or a compatible local endpoint. Stream replies, stop generation and return to saved conversations. |
| **Keep useful context** | Inspect where a memory came from, keep personal and project memory separate, and use remember or forget requests. AutoCompact rebuilds the active context while preserving the original history. |
| **Stay in control of coding work** | Inspect a workspace, review a plan and approve exact diffs. Run separately approved Python, JavaScript or TypeScript checks in an offline Alpine ARM64 guest. |
| **See what actually happened** | Review command results, mandatory checks and checkpoints. Resume interrupted work with evidence and restore verified SQLite backups. |
| **Explain ideas visually** | Step through interactive diagrams in Chat. Try the built-in example, export a step as PNG, or export scene source for Motion Canvas or Manim. |
| **Connect tools** | Discover supported tools from a local MCP endpoint, select one with `@`, review its exact arguments and inspect its receipt. |
| **Choose your workspace** | Start with Simple mode for Chat and memory. Switch to Advanced for Agent, workspaces, the Plugin Manager and system diagnostics. |

## Quick start

You need an **Apple Silicon Mac** with Xcode, stable Rust, Node.js **22.12+ on the 22.x line**, and Python **3.11 or later**. The 1.0.0 source build was validated on macOS 27.0. Check your model provider's system requirements separately.

```sh
git clone https://github.com/Perrodevs/Continuum.git
cd Continuum
npm ci
python3 tools/release/macos-release.py build --source-commit "$(git rev-parse HEAD)"
```

1. Open `Continuum.app` in `src-tauri/target/aarch64-apple-darwin/release/bundle/macos/`.
2. Start the local server in LM Studio or Ollama. Choose a chat model in Continuum's **Setup Wizard** and send your first message.
3. To work on code, switch to **Advanced**, add a folder and open **Agent**. Follow the sandbox guide to prepare the verified Alpine artifacts before running commands.

The build is signed locally for use on your Mac. GitHub hosts the source. [Installation and troubleshooting](docs/INSTALLATION.md#build-from-source-on-apple-silicon) · [Sandbox setup](docs/SANDBOX_SETUP.md)

## Inside Continuum

The screens below show earlier native validation runs using synthetic workspaces and the bundled reference tool.

| Review an offline command | Discover local MCP tools |
| --- | --- |
| ![Agent reviews the arguments, snapshot and resource limits of a TypeScript command in an offline guest](docs/images/genesis-003-terminal.jpg) | ![Plugin Manager shows the connected Continuum Reference tool and its catalog](docs/images/tool-validation-001.jpg) |
| [Command approvals](docs/COMMAND_APPROVALS.md) · [Verification Engine](docs/VERIFICATION_ENGINE.md) | [Plugin Manager](docs/PLUGIN_MANAGER.md) · [MCP setup](docs/MCP_INTEGRATION.md) |

## How it works

```mermaid
flowchart LR
    UI["Tauri + React desktop"] --> Host["Rust coordinator"]
    Host --> Model["Local model provider"]
    Host --> Store["SQLite memory and journal"]
    Host --> Review["Workspace policy and exact approval"]
    Review --> Guest["Offline Alpine ARM64 guest"]
    Review --> MCP["Local MCP tools"]
    Guest --> Store
    MCP --> Store
```

The model proposes changes. Continuum checks the workspace boundary, verifies the reviewed inputs and records what ran. The guest receives a disposable copy with networking disabled. On restart, Continuum keeps evidence and asks for review when the outcome is uncertain. [Architecture](ARCHITECTURE.md) · [Security](docs/SECURITY.md) · [Memory privacy](docs/MEMORY_PRIVACY.md)

## Verification

The 1.0.0 validation recorded **210 Rust tests, 40 frontend tests, 13 packaging checks and 11 real offline VM scenarios**. A disposable native profile completed Setup, received a real Qwen3.5 reply, approved an exact file edit and command separately, ran an independent Python test, recovered the receipt after restart and restored a backup. [1.0.0 validation](docs/PRODUCTION_PREFLIGHT.md#100-stable-source-build) · [Project Genesis](docs/genesis/EXPERIMENT_003.md)

Agent plans can still be incorrect. Review proposals and inspect the actual verification evidence. Voice Mode is disabled. The Telegram companion currently supports basic status and opt-in Chat cancellation, with real delivery still pending. Authenticated GitHub operations and prebuilt installers remain outside the verified 1.0.0 scope. [Telegram companion](docs/TELEGRAM_COMPANION.md) · [Known issues](KNOWN_ISSUES.md)

## Development

```sh
npm run tauri dev
npm test
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

Use a dedicated profile for native testing. Keep databases, backups, models, credentials and build artifacts outside Git. [Contributing](CONTRIBUTING.md) · [Testing](docs/TESTING.md) · [Changelog](CHANGELOG.md) · [Roadmap](ROADMAP.md) · [Product ideas](FUTURE_FEATURES.md#ideas-to-validate-after-10) · [Visual libraries and credits](docs/VISUAL_EXPLANATIONS.md)

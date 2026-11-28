# Setup Wizard & User Experience · 0.9.0 Alpha validation

Status **PARTIAL**. The milestone is based on verified 0.8.3 commit `a83f5ad`. All native UI activity used a signed `dev.posho.continuum.setupvalidation` bundle and its separate SQLite directory. The guarded launcher rejected the production bundle. The ordinary profile and prior Genesis artifacts were outside validation.

## Independent assignments

| Scope | Implementation and observations |
| --- | --- |
| Setup Wizard | Four resumable steps, model selection with observed context, explicit optional memory preference and a dependency review handoff. The focused tests cover step bounds and model configuration preservation. |
| Providers and dependencies | Separate installation, reachability, catalog completeness and residency. Conservative deterministic fit, pinned artifact metadata and a bounded cancellable installer. The observed upstream redirect was added to the fixed HTTPS allowlist and checked with HEAD. |
| System Health and accessibility | Independent sources for storage, memory, voice, provider, model, MCP, resources and Sandbox. It avoids inferring absence from an incomplete catalog, understands loaded instance aliases and manages keyboard focus on entry. |
| Primary integration | Simple and Advanced navigation, preference persistence, guard rails for signed validation, download consent and restart evidence. |

## Native and automated results

- A new profile showed the Simple navigation and Setup invitation. Tab reached Continue and Return advanced to model selection. Each new step focused its heading. LM Studio was detected and reported two installed models. A selected Qwen2.5-Coder entry saved without loading it and System Health showed Installed with no active residency.
- Quit and restart restored the selected model and resumed the wizard at Optional features. Finishing with optional components unchanged persisted step 3, completion and dismissal. Advanced exposed Agent, workspaces, Plugin Manager and diagnostics. Returning to Simple kept the fictional conversation and its explicit source-linked memory. The final signed bundle reopened with Simple and the sample conversation intact. The collapsed sidebar still provided named Chat and Settings controls. The validation app exited normally.
- The production app and dedicated validation bundle built for Apple Silicon with local ad hoc signatures. The native screenshot was inspected in the validation tool and showed the download preview before any consent action. The review exposed a tall Simple status strip and a long source URL. The final layout puts the status on one row and moves the exact address to the source disclosure while keeping the publisher and size visible.
- Download fixtures exercised wrong consent, cancellation, size and digest mismatch, conflicting destination, prior staging recovery and unsafe links. An official HEAD request followed the approved CDN redirect and returned the expected 147,951,465 bytes in metadata. The native review showed 141.1 MiB and MIT. The final native build verified the size and digest of a local copy of the real artifact, then removed that disposable copy after review. No payload was transferred.
- Regression passed with 180 Rust tests and 27 frontend tests. There were 30 opt-in Rust scenarios in the default ignored set. The real offline calculator scenario was run separately and executed eight Python tests, verified exit code 0 and confirmed cleanup. Rust formatting, strict Clippy, frontend production build and Gitleaks passed.
- SQLite remained on schema 015. The disposable native database passed integrity and foreign-key checks and contained the final onboarding state and the fictional receipt. Existing schema upgrade and backup/restore cases passed in disposable test data.

## Remaining coverage

General-purpose LLM downloads and removal are handled by LM Studio or Ollama. Real Whisper transfer and cancellation against the external CDN remain separate from the consent and fixture checks. Full VoiceOver traversal and live provider chat remain open. Ollama did not answer on the standard local port, and LM Studio had no loaded model during the setup acceptance pass. The prior physical microphone and authenticated GitHub checks remain deferred. The applicable prior deferrals carry to Project Genesis — Final Validation. No 0.9.1 work starts here.

[Setup guide](SETUP_EXPERIENCE_PLAN.md) · [System Health](SYSTEM_HEALTH.md) · [Performance](PERFORMANCE.md)

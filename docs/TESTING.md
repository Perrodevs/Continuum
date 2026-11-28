# Testing Continuum

## Validation strategy

| Layer | Execution and evidence |
| --- | --- |
| Rust and frontend | Automated fixture tests cover state, approval boundaries, typed presentation, context budgeting, database migration and data integrity. Run scope-specific regressions first and a complete release suite for the candidate. |
| Development VM | Automated opt-in suites use pinned artifacts and disposable projects. Record actual exits, test counts, timeouts, cleanup, and interrupted recovery. Run guests serially and keep results separate from native UI observations. |
| Local model and provider | Use installed models, one heavy workload at a time, and synthetic objectives. Record model, adapter, effective context, completion state and reported usage separately from estimates. Verify expected behavior independently. |
| Native macOS | Drive the exact candidate through the real UI in a disposable profile. Record steps and terminal or persistence receipts for first chat, two drafts, memory, exact file approval, offline command, and restart. |
| Security and privacy | Use synthetic secrets and content to check scope, export, disclosure, revocation, cancellation and replay prevention. Real credentials and normal user profiles remain outside validation. |
| Hardware and accessibility | Keyboard and access-tree checks can be automated or observed. Spoken VoiceOver and physical audio require operator observations. Audio qualification is deferred while Voice is hidden. |
| Distribution | Verify the exact build digest, signature, entitlements, notarization and clean installation on supported hardware. The authorized owner supplies Developer ID and controls publication. |

[Latest functional results](NATIVE_FUNCTIONAL_VALIDATION_093.md) · [Acceptance matrix](RELEASE_READINESS.md)

## Automated checks

```sh
npm ci
npm test
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --locked --manifest-path src-tauri/Cargo.toml
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

The test suite covers migration and future-version rejection, FTS scope and ranking, pins and duplicates, scope-restricted exports, likely credentials in exports, context hard limits, successful extraction and corrupt/failed compactions, preservation of prior versions, regeneration history, automatic backup policy, validated restore and safety copies, interruption after forcibly terminating a separate process with a temporary workspace, three tasks and a verified requirement, changed-file detection, checkpoint integrity, scoped workspace reads, stream decoding, and loopback endpoint validation.

## Live providers

Run with both local servers running and the model IDs set to models installed on the test machine.

```sh
CONTINUUM_LM_MODEL='qwen/qwen3.5-9b' \
CONTINUUM_OLLAMA_MODEL='smollm2:135m' \
CONTINUUM_EMBED_MODEL='text-embedding-nomic-embed-text-v1.5' \
cargo test --locked --manifest-path src-tauri/Cargo.toml \
  live_local_providers_stream_cancel_and_reopen -- --ignored --nocapture
```

This test uses the application’s Rust streaming path, a disposable database, a temporary authorized workspace, a tracked requirements file, tasks and a pinned requirement. It streams with LM Studio, reconciles a persisted interrupted attempt, verifies the workspace and restores the task snapshot, switches to Ollama and then an OpenAI-compatible endpoint, checks counters, tests cancellation and a provider error, and validates the saved history and switch checkpoints. The optional variable also tests a real embedding batch.

An early 0.2 integration attempt ran out of visible response on the reasoning model. The fixture now asks for a short explicit answer and uses the larger output reserve supported by the model. An expanded rerun passed across the two native adapters and the compatible path. The final rerun used Ollama’s loopback /v1 server for the compatible adapter. Estimated and provider-reported usage stay separate.

## Native desktop

The macOS arm64 release bundle built and launched as 0.2.0. A separate pre-migration safety copy passed SQLite integrity. The app database advanced from schema 2 to 3 and still passed SQLite and foreign-key checks. Interactive AX inspection verified the Chat landing view, Agent Plan, the Context Inspector, backup controls in Settings, and the successful Diagnostics result. Backup replacement and interruption exercises used disposable databases rather than the active user database.

## 0.2.1 Memory Integrity

The 0.2 baseline passed 19 Rust tests and schema 3 integrity checks. Run `npm test`, `npm run build`, Rust formatting, `cargo test --locked`, and strict Clippy. The 0.2.1 suite adds real filesystem backup checksum validation, migration rollback, scoped revisions and retired IDs, a corrupted primary plus WAL fixture, redacted diagnostics, journal reconciliation, provider count comparison and long-session stress. The existing live fixture accepts optional `CONTINUUM_QWEN_TOKENIZER` and `CONTINUUM_SMOLLM_TOKENIZER` path variables for real local encoder files. See [Stress testing](STRESS_TESTING.md) for measurements.

### 0.2.1 results

- 28 Rust tests passed. The one live test is opt-in and passed separately with LM Studio, Ollama and Ollama's OpenAI-compatible adapter.
- Two frontend tests passed. Rust formatting, strict Clippy, TypeScript/Vite and both macOS arm64 bundles passed.
- Qwen3.5 and SmolLM2 public tokenizer configurations loaded in the real-provider fixture. LM Studio and native Ollama returned 116 and 149 provider input tokens respectively on those synthetic requests. The compatible adapter used fallback counts without reported usage.
- The optimized app opened as 0.2.1, backed up the primary from schema 3, migrated to schema 4, and passed quick_check, integrity_check, foreign-key, and FTS checks. The pre-migration manifest checksum was checked independently.
- In a debug instance with only a temporary profile, a damaged primary and WAL triggered the native recovery screen. The verified legacy backup restored a synthetic memory, the replacement reopened at schema 4, and the damaged file and WAL were preserved byte-for-byte.
- Initial development checks caught a compaction reserve regression and a TypeScript initialization-order error. Both were fixed and passed in final runs. Gemma-specific fixtures and cross-platform builds were not executed.

## Agent Core tests

The Agent tests use disposable databases and workspaces. They cover Plan restrictions, scoped and revoked access, approval integrity, malformed arguments, conflicts, blocked command proposals, interrupted writes, evidence persistence, and reverse edits. The Git fixture tests a loose object and untracked files without invoking Git.

```sh
CONTINUUM_LM_MODEL=qwen/qwen3.5-9b cargo test --locked --manifest-path src-tauri/Cargo.toml live_calculator_agent -- --ignored --nocapture
CONTINUUM_LM_MODEL=qwen/qwen3.5-9b CONTINUUM_LIVE_NATIVE_TOOLS=1 cargo test --locked --manifest-path src-tauri/Cargo.toml live_calculator_agent -- --ignored --nocapture
```

The calculator test plans with a real local model and asserts approval, contents, saved evidence and no replay after reopening SQLite. The native run also requires a completed `read_file` journal record. The generated code is never executed by this fixture. Isolated command execution, cancellation and exit status are outside the executable test surface.

### 0.3.0 results

- Passed 36 offline Rust tests, 2 frontend tests, Rust formatting, strict Clippy, TypeScript/Vite and the optimized arm64 macOS build.
- The calculator fixture passed both real LM Studio configurations on the final source. The native-read run took 5.26 seconds, and the structured-only run took 3.27 seconds. Recovery and permission checks also passed with disposable workspaces.
- The live Chat fixture passed on this branch in 39.48 seconds across LM Studio, Ollama and a local compatible endpoint. In two later runs Qwen returned no visible text during Chat generation, so this result was intermittent. Native Agent Plan used the same model successfully with planning-specific reasoning settings.
- Schema 005 migrated on native startup. The live primary and independently opened schema 4 backup passed SQLite integrity and foreign-key checks. The signed local arm64 process was verified. Interactive window inspection was deferred.

## 0.3.1 Execution Engine

Unit fixtures exercise command validation and fail-closed discovery, group approvals and per-file conflicts, partial group recovery and new approval for reversal, circular task dependencies, prerequisite gating, plan repetition, Chat diagnostics and combined provider frames. The actual calculator workflow uses a disposable SQLite database and two proposed files. Execution remains blocked. See [performance](PERFORMANCE.md) for timings and [provider compatibility](MODEL_COMPATIBILITY.md) for the observed matrix.

The 0.3.1 suite has 47 Rust unit and integration fixtures and two frontend tests. The separately invoked local provider tests verified Qwen Chat, native reads, grouped planning and the three-endpoint Chat lifecycle. The live alternate-provider planning fixture recorded an invalid Ollama model response and a compatible-endpoint timeout. The sandbox-dependent calculator test run, cancellation and timeout remain blocked.

Schema 6 launched on the local primary after two independently checked schema 5 copies. Counts for memory, conversations, agent runs and approvals, checkpoints and journal entries matched before and after. Existing automated restoration tests ran against disposable storage.

The final grouped Qwen retest passed after one attempt generated a test file without the requested unittest implementation. A valid file proposal and a matching hash certify publication only. The Python code was never run.

## 0.3.2 preflight

Fixtures cover deterministic input fingerprints, changes to command or file bytes, scope and size checks, link and ignore exclusions, permission revocation, and stale evidence nested under a parent task. Manual native UI review and guest validation are tracked in [pending user actions](../PENDING_USER_ACTIONS.md).

The 0.3.2 run passed 50 Rust and two frontend tests, strict Clippy, formatting and the offline macOS arm64 bundle. Two separately invoked provider fixtures passed. The compatible Chat endpoint reached its output limit and retained the partial text. The native-read calculator fixture passed in 3.67 seconds. No sandboxed commands ran.

## Sandbox Engine (partial)

Run the standard Cargo/Node suite. Snapshot fixtures use a disposable workspace and verify stale fingerprints, re-read boundaries, resource policy changes, permission revocation and no replay after reopen. The standalone Swift code builds with warnings as errors and rejects missing, linked or bad-hash boot artifacts. Production guest admission, live terminal streaming and app-owned interruption recovery remain acceptance tests. See [verification](SANDBOX_VERIFICATION.md).

The Sandbox Completion run passed 52 Rust and two frontend tests, formatting, strict Clippy, and the offline macOS production build. The signed helper started and stopped Alpine during all five developer checks. The opt-in Qwen calculator test executed one actual unittest after six sandbox diagnostic tests and retained its verification checkpoint on reopen. A model response that did not match the plan schema was rejected before staging. Further native UI verification was deferred because the graphical session was locked.

## Runtime Integration

Run the normal regression suite, followed by the ignored real-guest fixtures with CONTINUUM_RUNTIME_DATA pointing to the directory containing sandbox-artifacts. The integrated_runtime_ filter exercises calculator acceptance, lifecycle and coordinator crash recovery. Run live_qwen_integrated_calculator separately with CONTINUUM_LM_MODEL=qwen/qwen3.5-9b. The three-provider live Chat suite ran independently. Native WebView controls need manual review.

## Runtime Expansion

With pinned supplements available, run the ignored `integrated_runtime_` fixtures serially. They cover the original calculator, multi-profile fixtures and reports, cancellation, timeout, output limits and abrupt coordinator restart. Record runner counts separately from Rust harness tests.

## Final validation

The standard suite passed 61 Rust tests and six frontend tests. Eight opt-in guest scenarios passed serially. Live backend tests verified LM Studio, Ollama, the local OpenAI-compatible stream, cancellation and reopening. Five individual Qwen requests also returned visible content. Native execution, report publication, restart, and backup restoration evidence is listed in [Final validation](FINAL_VALIDATION.md).

## Continuity Engine regressions

Run `cargo test --locked --manifest-path src-tauri/Cargo.toml` and `npm test` for local checks. The Genesis fixture with the actual local model is opt-in:

```sh
cargo test --locked --manifest-path src-tauri/Cargo.toml agent::tests::live_genesis_001_planning_regression -- --ignored --exact --nocapture
```

The validation run passed 67 Rust tests, seven frontend tests, eight separately run real-VM scenarios and the live Qwen planning fixture. Scope includes 4K–32K allocation, oversized and duplicate native results, source range provenance, revoked grants, stale input on restart, and the original filename. The live regression accepts either a complete reviewable plan or a classified validation failure with zero published proposals. It rejects renewed context overflow. The VM suite exercises real isolation, outputs, approvals, reports, timeout, cancellation, and cleanup after coordinator restart. Existing migration and backup tests were retained.

In the native debug validation bundle on macOS arm64, a synthetic reserved path was rejected before a model request. The app was restarted, the saved attempt recovered through the Agent drawer, and the real model proposed the legitimate filename. The reviewer opened the source excerpt and proposal diff, then left the operation pending. The 1240 × 820 and zoomed windows and both sidebar states were inspected. A manual backup passed app verification and restored the same attempt history while revoking workspace grants.

Schema 008 was backed up and checked before migrating a disposable copy of Genesis history. The safety backup retained one conversation, two messages, five checkpoints and three historical Agent runs. On the migrated and restored profile, integrity, foreign keys and the planning attempt history passed. FTS was verified on a standalone post-migration copy. The profile had no prior memory or runtime rows. The separate populated database tests cover retained runtime evidence.

The final live fixture verified a pending file proposal and a separately blocked command proposal, with zero applied files and zero commands run. The signed optimized bundle also opened a native window under its own disposable bundle identifier and displayed 0.4.0 Alpha. Interactive inspection, recovery, and backup restore used the debug validation profile.

## Planning Reliability · 0.4.1

Verified 71 Rust tests, seven frontend tests, eight real-guest scenarios, formatting, strict Clippy, and the signed local production build. The signed debug validation app reported 0.4.1 Alpha and completed the native Genesis flow. A disposable SQLite 009 copy passed integrity, foreign keys and FTS checks. No migration was required.

[Benchmark procedure and results](AGENT_BENCHMARKS.md) · [Genesis 003](genesis/EXPERIMENT_003.md)

## 0.6.1 Genesis Benchmark

The offline harness tests validate all 30 fixture SHA-256 seals and command profiles, partition admission, prompt isolation, failure classification, source-bound matching, metric denominators, sidecar recovery, pause boundaries and held-out correction redaction. The ignored `live_genesis_benchmark` test supplies reviewed model candidates to the normal exact proposal and guest approval pipeline. It writes reports separately from the production SQLite profile.

The existing ten real guest scenarios passed serially in 124.51 s. They covered Python, JavaScript and TypeScript, independent compiler evidence, report publication, nonzero test discovery, mutation behavior, cancellation, deadlines and interrupted guest cleanup. The shared four-role Qwen read-only regression completed separately and recovered its receipts. Exact benchmark task evidence is documented in [the matched evaluation](SURGICAL_EDIT_COMPARISON.md).

## 0.6.2 Adaptive Model Intelligence

Qualification in the pinned offline guest validated all five v1.1 withheld evaluators and reproduced the two v1 evaluator defects. The tests cover suite and control hash binding, source-range protection, exact TypeScript statement parsing, capability fallback, numbered routing fixtures and interruption recovery. Both completed benchmark partitions reopened with byte-identical serialized reports and no reissued command. The v1 repeat retained 40 guest execution IDs and v1.1 retained 18. The native build is independently verifiable. Interaction remains deferred in PENDING_USER_ACTIONS.md.

## 0.7.0 Personality Engine

The suite passed 146 offline Rust tests, 12 frontend tests and 10 separately run offline guest tests. Personality coverage includes precedence and global following, invalid and over-limit imports, no authority from custom instructions, exact-definition revisions, canceled queued work, bounded context with optional style omission and schema 012 to 013 backup and restore. Native validation and LM Studio receipts are in [Personality Validation 001](PERSONALITY_VALIDATION_001.md).

## Setup and System Health

Run the Rust setup preferences and inventory tests against scratch databases, fake provider responses and controlled artifact fixtures. Run `npm test` for setup state and renderer classification tests. For native checks use only the signed `dev.posho.continuum.setupvalidation` bundle, prepared with `tools/voice/launch-validation.sh`. Cover a new profile, a partially completed wizard after restart, the Simple/Advanced switch, missing models, diagnostics and explicit download review. Physical voice remains deferred to Final Validation.

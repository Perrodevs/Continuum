# Continuum Tool Intelligence Validation — 001

Use disposable conversations and synthetic fixtures. Keep each approval attached to its reviewed arguments. Tool tests run with `cargo test --locked --manifest-path src-tauri/Cargo.toml tools::`.

| Scenario | Regression |
| --- | --- |
| General conversation, workspace inspection, project memory, exact mention, multi-tool selection, unavailable integration | Deterministic ranking checks, plus keyboard/cursor editing utilities in the frontend suite. |
| Malformed, denied, expired, changed and reused calls | Backend rejects malformed schema arguments and unauthorized digests before the fixture can mutate. |
| Read and controlled mutation | Read retrieves the counter. Increment requires a separate exact approval. |
| Modern and legacy HTTP lifecycle | Real loopback sockets cover JSON, request-scoped SSE, initialization, session headers and explicit disconnect. |
| Timeout, cancel and transport failure | Reference fixture distinguishes stop outcomes. An HTTP connection dropped after dispatch returns outcome unknown, with one observed dispatch. |
| Untrusted output and credentials | Synthetic prompt injection stays in the inert response. Pattern-redaction, no forwarded credentials, proxy/redirect rejection and response length limits have independent checks. |
| Interrupted operation and restart | A durable running operation becomes outcome unknown. Pending approval expires. Neither operation dispatches on reopen. |
| Compaction | The summary preserves scoped journal IDs. No invocation is rebuilt from compacted content. |
| Workspace isolation and permission revocation | The unified route delegates path validation and rejects previously proposed reads after revoke/re-grant. Existing traversal and symlink checks remain in the baseline suite. |
| Migration | Synthetic schema 010 data receives a standalone verified backup and survives upgrade and restore. |

## Native macOS evidence

The separately identified validation bundle used a synthetic SQLite profile and Qwen3.5 9B through LM Studio, explicitly loaded with an 8,192-token context. The model streamed two Chat responses. Continuum independently selected the reference read from natural language in 127 µs. The reviewed read returned 0. In a separate turn, the keyboard autocomplete selected `@reference:counter_increment` and the selector persisted the explicit reason in 55 µs. The reviewed invocation supplied `{"amount":2}` and changed the fixture counter to 2. Each call required its own approval. Qwen supplied conversational output, and neither response dispatched a tool.

After quitting and relaunching the validation bundle, the native Tool Inspector showed the original two completed operations and the clean-shutdown checkpoint. No duplicate operation appeared. The connection was no longer active. The validation database reports schema 011, `integrity_check=ok` and zero foreign-key violations. The locally loaded model was unloaded at the end.

![Plugin Manager in the separate native validation profile](images/tool-validation-001.jpg)

## Regression and coverage

The suite verified the tools transport over local sockets and the two-tool workflow in the native Chat composer. Native Agent tool selection and third-party account flows were not exercised. The offline Apple Silicon guest completed all ten pre-existing real VM scenarios, including the interruption and mutation-review fixtures. The modern and legacy HTTP fixture servers were synthetic. No production account was connected.

**Milestone status: PARTIAL.** Local MCP and individually approved execution work. The initial release still lacks isolated third-party stdio, remote OAuth with a credential store, broad intent-to-MCP selection, and session-scoped external read grants. See [technical debt](TECHNICAL_DEBT.md) for the remaining integration work.

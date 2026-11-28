# Security

- The Rust HTTP client uses fixed loopback endpoints, with proxies and redirects disabled. The provider process receives the selected prompt and may maintain its own logs. Its server and model settings are managed outside Continuum.
- The window exposes a small Tauri IPC surface and a content security policy. Markdown is rendered without raw HTML, external images or navigable links.
- Registration creates disabled read permissions. The user grants or revokes access per workspace. Relative paths are validated and operations are rooted in a directory capability. File previews are regular UTF-8 text up to 256 KiB. Directory listing is capped at 500 entries. The project browser reads on user request and does not attach file content to prompts.
- Access attempts record an operation and result in the audit table. A crash can leave a started entry. This audit does not include file contents. Agent writes capture and recheck the workspace device and inode. Concurrent same-user filesystem mutation remains a residual risk.
- The Alpha accepts no API credentials. The model can propose writes. Rust requires a workspace grant and a matching explicit approval before Apply. Command execution is unavailable. Future credential handling must use the OS vault and avoid logging secrets. Future execution must enforce scoped permission, preview, explicit destructive approval and revalidation in Rust.
- Conversation and memory contents are stored as local SQLite data without application-level encryption. Backups have the same sensitivity as the live database.

Alpha 0.2 adds an unauthenticated OpenAI-compatible adapter for numeric loopback addresses ending in /v1. Redirects, proxy inheritance, URL credentials, query strings and fragments are rejected or disabled. Authenticated providers and OS credential storage remain pending. Optional embeddings use a fixed local LM Studio server, and opt-in text retrieval is restricted by workspace and budgets. Memory text has no permission authority. Project export includes only selected-scope notes and excludes app configuration. Its secret heuristic is not exhaustive. The restore flow uses a checked local backup and disables inherited read grants and automatic retention settings.

## Recovery and diagnostics in 0.2.1

Diagnostic exports use allowlisted state, timestamps, schema and aggregate error/count fields. They exclude notes, prompts, raw SQLite errors, model output, file paths and credentials. SQLite backups and preserved files remain local, retain original user data and can contain sensitive text that a user typed into the application. Continuum stores no provider credentials in SQLite. The recovery screen has no database write access before explicit replacement confirmation.

## Agent-specific boundaries

Filesystem operations use directory capabilities and safe relative names. The Agent skips symbolic links, ignored paths and known sensitive path and content patterns. Unix file reads also use nonblocking and no-follow flags for the final component and reject shared hard-linked text files. Pattern checks are heuristic. Registered workspace source can be sent to the chosen loopback model provider and permitted file snapshots are retained in the local database.

Edits check the original contents immediately before publishing and re-read the applied file. Atomic rename and hash checks reduce conflicts, but do not provide a compare-and-swap against a hostile simultaneous same-user writer. Revoking access invalidates outstanding approvals; previously observed local journal records remain available for audit.

## Execution boundary in 0.3.1

An installed runtime indicator cannot establish isolation. Continuum does not spawn commands from terminal proposals in this build. A future verified backend must restrict guest files, credentials, network, privileges, temporary storage and resources, and provide whole-guest cancellation and cleanup. Keep workspace policy checks in Rust and require individual approval of each validated command.

Grouped file approval hashes the selected proposals. Publication is sequential. Each file is independently checked before staging and again at publication. Non-cooperating same-user concurrent writers can still race a filesystem check. Startup records partial progress and opens review without replay.

Command input review requires the current workspace read grant, the same registered root identity and the exact saved proposal digest. Ignored paths, hidden paths, links and files matching known credential patterns are excluded by the workspace policy. Secret detection is heuristic. The IPC returns only relative names, sizes and hashes. It makes no guest transfer and cannot be used to approve execution.

The Sandbox Manager exposes no host or guest execution IPC. Its one input copy is derived from the exact reviewed command and current authorized workspace bytes. Entry, size and link exclusions remain in force. SQLite stores resource settings and operation metadata; the copy is volatile. [Sandbox security model](SANDBOX_SECURITY_MODEL.md)

## 0.4.0 workspace path admission

Agent normalizes workspace-relative paths and continues to reject dot components, absolute roots, hidden or generated locations, Git internals, and secret-like names. Names containing `token` can pass for supported source extensions unless they match credential-oriented names. For example, `tests/token-label.test.mts` is valid while `tokens.txt`, `access_token.ts`, and private keys are excluded. The same gate is used for source, proposals, reviewed snapshots, and report publication. Ignore rules, workspace identity, symlink and hard-link checks, and content scanning still apply. Known source paths in the objective are checked ahead of generation. Filename and content rules reduce accidental disclosure and do not identify every possible secret embedded in arbitrary project text.


## 0.9.1 Native boundary validation

Standard Ollama model dispatch checks the installed local catalog and model metadata. Use independently trusted custom compatible endpoints. Workspace preview and Agent share exclusion and read policy. Managed SQLite rejects linked artifacts and bounds lock contention. Validation and test override directories use separate credential service identities. [Security assessment](SECURITY_VALIDATION_091.md) · [Privacy boundaries](PRIVACY.md)

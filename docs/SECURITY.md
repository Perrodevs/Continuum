# Security

- The Rust HTTP client uses fixed loopback endpoints, with proxies and redirects disabled. The provider process receives the selected prompt and may maintain its own logs. Its server and model settings are managed outside Continuum.
- The window exposes a small Tauri IPC surface and a content security policy. Markdown is rendered without raw HTML, external images or navigable links.
- Registration creates disabled read permissions. The user grants or revokes access per workspace. Relative paths are validated and operations are rooted in a directory capability. File previews are regular UTF-8 text up to 256 KiB. Directory listing is capped at 500 entries. The project browser reads on user request and does not attach file content to prompts.
- Access attempts record an operation and result in the audit table. A crash can leave a started entry. This audit does not include file contents. Workspace folder replacement and hostile same-user filesystem mutation need stronger identity controls before enabling writes.
- The Alpha accepts no API credentials and exposes no shell, write or execution IPC to models. Future credential handling must use the OS vault and avoid logging secrets. Future execution must enforce scoped permission, preview, explicit destructive approval and revalidation in Rust.
- Conversation and memory contents are stored as local SQLite data without application-level encryption. Backups have the same sensitivity as the live database.

Alpha 0.2 adds an unauthenticated OpenAI-compatible adapter for numeric loopback addresses ending in /v1. Redirects, proxy inheritance, URL credentials, query strings and fragments are rejected or disabled. Authenticated providers and OS credential storage remain pending. Optional embeddings use a fixed local LM Studio server, and opt-in text retrieval is restricted by workspace and budgets. Memory text has no permission authority. Project export includes only selected-scope notes and excludes app configuration. Its secret heuristic is not exhaustive. The restore flow uses a checked local backup and disables inherited read grants and automatic retention settings.

## Recovery and diagnostics in 0.2.1

Diagnostic exports use allowlisted state, timestamps, schema and aggregate error/count fields. They exclude notes, prompts, raw SQLite errors, model output, file paths and credentials. SQLite backups and preserved files remain local, retain original user data and can contain sensitive text that a user typed into the application. Continuum stores no provider credentials in SQLite. The recovery screen has no database write access before explicit replacement confirmation.

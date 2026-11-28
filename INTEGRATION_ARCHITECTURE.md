# Integration architecture

## Existing baseline

The Rust tool registry, grants, credentials, protocol adapters, and journal already back the Plugin Manager and Tool Inspector. Current integration evidence covers local Streamable HTTP and bundled reference discovery, refresh, and revocation. GitHub REST and official MCP have read-only presets and separate Keychain credential audiences. Live authenticated repository reads remain blocked pending repository-specific authorization. Generic remote MCP OAuth and arbitrary third-party stdio remain unavailable. [MCP integration](docs/MCP_INTEGRATION.md) · [Tool security](docs/TOOL_SECURITY.md) · [Native evidence](docs/NATIVE_FUNCTIONAL_VALIDATION_093.md)

## Proposed connector contract

| Boundary | Design |
| --- | --- |
| Registration | Persist an opaque connector identity, pinned endpoint or local transport, capability versions, and user-visible account label. Validate definitions and classify data and effect before exposing a tool. |
| Discovery | Runtime validates a bounded catalog and input schema. Keep an allowlist for supported transports and connector families. Review changed capability identities and invalidate stale approvals. Filter tool descriptions by task and permission before including them in model context. |
| Authentication | Keep secrets in OS-managed storage. Bind issuer, account, exact endpoint and permission scope to opaque references. Use narrowly scoped service-specific tokens or verified OAuth with PKCE and callback binding where appropriate. Refuse mismatched audiences and require reauthorization after expiry or revocation. |
| Approval | Bind every reviewed operation to connector, workspace, account, destination, canonical arguments, policy and expiry. Preview the specific data leaving the device, even for a read if its query carries user data. Keep read, write, share and automated grants separate. Require fresh review when material fields change. |
| Execution | Rust dispatches the approved registered operation. Model responses, connector results and remote text are untrusted. Sandbox guest networking and host command boundaries stay independent of connector transport. Validate result schemas and cap pagination, response sizes, wall time and concurrency. |
| Failure and lifecycle | Surface disabled, disconnected, authorization required, ready, running and interrupted states based on evidence. Cancel where supported and record uncertain effects. Retry safe reads only within budget. Reconcile external mutations before any repeat. Disconnect stops new dispatch and revokes pending approvals. |
| Audit and recovery | Persist a redacted operation ID, connector and capability identity, scope, approval reference, duration, result class and integrity metadata. Retain raw results only under an explicit data policy. Expired grants and uncertain mutations never replay automatically after restart. |

The frontend presents connector status and exact review. It receives public metadata and receipts through typed IPC. Credentials remain outside the WebView, SQLite, model prompts, logs, synchronization and exported diagnostics.

## Initial integration order

| Target | Proposed operations and acceptance boundary |
| --- | --- |
| GitHub | Qualify existing authorized repository metadata, branch and commit reads first. Add PRs, issues and code review in bounded increments. Comments and writes require destination-specific review. |
| MCP | Harden catalog validation and scoped discovery. Qualify generic remote authorization separately from loopback and bundled stdio. Add transport support only after lifecycle, authority and cancellation checks pass. |
| REST APIs | Register explicit methods and endpoints per connector. Bound redirects and requests and reject unchecked destinations. Qualify response‐schema, auth-failure and pagination behavior with fixtures. |
| Telegram | Optional companion with one paired account, locally started polling, fixed responses and a separate opt-in to cancel Chat. Synthetic protocol and boundary tests are in place. Live delivery awaits operator validation. [Telegram companion](docs/TELEGRAM_COMPANION.md) |
| Discord and Slack | Start with approved destinations and notification previews. Qualify room/account scopes, duplicate delivery and unexpected recipient handling before enabling sends or external conversations. |
| Google Drive, Calendar, Gmail | Start with narrowly scoped reads. Review exact recipients, files or events for writes. Test permission loss and deletion semantics before management operations. |
| Spotify and Notion | Start with read-only metadata. Gate playback control and edits on account scope, distinct capabilities and reviewable evidence. |

Each adapter needs a local protocol or synthetic fixture, independent permission and revocation tests, then a separate native run with an authorized disposable account or repository. Live credentials remain optional during local development.

[Model routing and future products](FUTURE_FEATURES.md) · [Milestones](MASTER_ROADMAP.md)

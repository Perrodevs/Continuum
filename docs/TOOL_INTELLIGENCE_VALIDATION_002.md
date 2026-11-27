# Continuum Tool Intelligence Validation — 002

| Task | Evidence | Result |
| --- | --- | --- |
| A · MCP | Local HTTP JSON/SSE lifecycle tests and a subprocess test against the signed executable verified initialization, catalog and approved-call protocol behavior. Wrong RPC IDs, unknown operations, redirects and oversized results are rejected. | Verified through automated tests. Native window review pending. |
| B · GitHub | Controlled tests verify audience binding, rejection of mutations and unsafe paths, scope injection, read-only tool ranking and preventing credentials from reaching a local MCP endpoint. | **BLOCKED** on user authorization. No account request or private tool result is claimed. |
| C · Agent | Live Qwen3.5 9B at 8,192 tokens generated an accepted read-only plan with a checkpoint in 6.44 s. The Rust integration harness exercised the actual registry, separately approved two reads, and recovered exactly their two IDs after reopening SQLite. | Backend passed. Native workflow blocked because Computer Use declined access to the validation app. |
| D · Session permissions | Exact grant, repeated read, other-session denial, mutation denial, immediate revoke, expiry and empty permissions after restart. | Automated regression passed. |
| E · Ambiguous catalogs | Synthetic catalogs of 10, 50, 100 and 500 entries each used 60 runs. Equal matches return candidates and require clarification. A specific request selects the corresponding tool name. | Automated regression passed. |
| F · Security and recovery | Existing loopback, untrusted-result, revocation, restart and unknown-outcome tests passed. Added tests for credential audience, Keychain round-trip, strict stdio handshake and Plan Mode mutation rejection. | Automated regression passed. |

The stdio fixture runs the exact current executable under a fixed argument with an empty environment and disposable working directory. It implements only its compiled JSON-RPC handlers and exposes one static status read. This verifies the controlled transport. OS-level isolation for arbitrary executables remains unavailable.

The initial native launch through Computer Use returned “Computer Use was not approved to use Continuum.” No screenshot or native UI verdict is attached for 0.5.1. The existing 0.5.0 screenshot remains historical evidence. [Pending user actions](../PENDING_USER_ACTIONS.md)


Final checks passed with 118 normal Rust tests and 9 frontend tests. Ten real Apple Silicon VM scenarios passed separately in 125.60 s. The Keychain test and live model harness also passed as independent opt-in checks. Formatting, strict Clippy, frontend build, release packaging and local signature verification passed. Production bundle version 0.5.1 measures 31.10 MiB. Gitleaks found no secrets in the staged changes or reviewed history.


## 0.5.1 final integration validation · 2026-11-27

**BLOCKED** for the authenticated and interactive scope. Verified the 0.5.1 production signature and the separately signed disposable bundle before requesting native access. That request returned “Computer Use was not approved to use Continuum.” The disposable profile has no database available to inspect yet. No authenticated request or native operation was performed in this pass. REST and official MCP both await manual authorization, and each transport will be recorded independently.

The existing build and regression evidence remains applicable. No production code changed. The targeted schema 011 restoration test passed again on a temporary database, including integrity and foreign-key validation. The earlier live Qwen backend test and the replay checks remain backend evidence. [Manual handoff](../PENDING_USER_ACTIONS.md)

### Deferral decision

The project owner deferred authenticated GitHub REST/MCP and final native interactive validation to 0.9.1 on 2026-11-27. The blocked checkpoint above remains historical evidence. Keep 0.5.1 **PARTIAL**. [Deferred acceptance checks](TECHNICAL_DEBT.md#deferred-to-project-genesis--final-validation-091)

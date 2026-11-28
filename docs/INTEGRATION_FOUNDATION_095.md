# Continuum 0.9.5 Alpha · Integration Foundation

## Native validation

An optimized arm64 Tauri bundle ran on macOS 27.0 in a fresh disposable profile. The server was a local test process bound to a random numeric loopback port. It reported a supported `sample_report` tool and a definition with an unsupported regular expression. No model inference or authenticated service was needed.

| Action | Observed result |
| --- | --- |
| Save and connect | Saving a configuration left it disconnected. Starting discovery fetched the catalog. Plugin Manager reported one usable tool and one excluded definition. Discovery took 16 ms on the first check and 1 ms on refresh. |
| Prepare a call, then refresh the catalog | The first review displayed its destination and the proposed `{"count":2}` arguments. Refresh revoked that review. The tool activity showed the reason, and the journal had no dispatch timestamp for it. |
| Approve a fresh call | The exact review showed `{"count":3}` and the local destination. The server logged exactly one `tools/call`, with count 3. The inspector displayed the fixture receipt and three items as untrusted output. Both arguments and payload were fictional. |
| Disconnect and restart | The catalog stayed unavailable until an explicit reconnection. The completed and revoked receipts returned in the inspector, and the server received no replay. |
| Inspect the database | Schema 015, integrity check passed, zero foreign-key violations. The tool records store argument and result lengths. Raw tool payloads stay ephemeral. |

## Automated validation

- 198 Rust and 37 frontend tests passed. The standard Rust suite left 31 opt-in tests ignored.
- A new loopback regression exercises discovery, excluded schemas, catalog revision, stale digests, exactly one dispatch, disconnect and restart. The expiry regression checks that inspecting one conversation closes both pending records without dispatch and leaves another conversation unchanged.
- The real offline VM smoke test passed the exact-byte comparison controls and checked that restart did not replay the approved command. The full native guest matrix was last run on 0.9.4.
- Rust formatting, strict Clippy, frontend production build and an optimized arm64 native test bundle passed.

## Scope

The build used a separate application identifier and had no distribution signature. Live GitHub REST/MCP remains deferred. Third-party stdio launch and generic remote MCP authorization remain outside this Alpha. VoiceOver and a signed, notarized clean installation remain open release gates. [Plugin Manager workflow](PLUGIN_MANAGER.md) · [Tool security](TOOL_SECURITY.md) · [Release readiness](RELEASE_READINESS.md)

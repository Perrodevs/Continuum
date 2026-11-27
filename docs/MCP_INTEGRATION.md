# MCP integration

Continuum implements a bounded Streamable HTTP tools client for already-running servers on numeric loopback addresses. The local server is launched and configured outside Continuum. The app opens no listening port. The bundled in-process reference handles deterministic JSON-RPC tool requests without launching a child process.

- For MCP 2026-07-28, the client probes with `server/discover` and subsequently carries the protocol version, client metadata and method headers per request.
- For older Streamable HTTP servers, supported handshake revisions are 2025-11-25, 2025-06-18 and 2025-03-26. The client sends `initialize`, confirms with `notifications/initialized`, carries the returned session ID when present, and attempts DELETE on explicit disconnect.
- Discovery uses `tools/list`. Invoke uses `tools/call`. Responses may be JSON or request-scoped SSE. The client matches responses to request IDs, bounds wire bytes and sends best-effort cancellation notifications. Transport errors after dispatch are recorded as outcome unknown.
- The official Rust SDK `rmcp` provides tool and result decoding. The transport layer uses the existing reqwest stack with explicit endpoint, retry, proxy, redirect, message-size and duration policies. JSON Schema validation uses `jsonschema` with HTTP and file resolution disabled.

Manual refresh invalidates outstanding proposals from the previous catalog. This subset supports a single catalog page. Automatic tool change subscriptions, legacy standalone SSE, stdio process launch, resources, prompts, elicitation, sampling, multi-round trips, custom parameter headers and remote authenticated transports are unavailable. Schemas requiring unsupported header annotations, regular expressions, or external references are excluded.

[Official versioning](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning) · [Streamable HTTP transport](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http) · [Legacy lifecycle](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle) · [Official Rust SDK](https://github.com/modelcontextprotocol/rust-sdk)

## 0.5.1 transport additions

The earlier limitations above describe 0.5.0. The current build adds a credential-bound GitHub MCP preset and the compiled `Continuum Stdio Reference`. GitHub accepts an explicitly provisioned fine-grained token at its fixed HTTPS read-only endpoint. General MCP OAuth discovery, PKCE, callback, refresh and arbitrary authenticated endpoints remain unavailable. The same local Streamable HTTP protocol revisions continue to apply. OAuth design must implement issuer and audience validation before exposing a general remote endpoint. [Current MCP authorization specification](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization)

The bundled stdio fixture uses MCP 2025-11-25, a 16 KiB line limit, a five-second process deadline, environment clearing and child cleanup. Third-party host launch stays disabled. [GitHub connection](GITHUB_INTEGRATION.md) · [Credentials](CREDENTIAL_MANAGEMENT.md)

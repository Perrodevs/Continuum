# Credential Manager

On macOS, GitHub credentials are entered in a native secure text field and stored as generic passwords through Security.framework. The WebView submits the repository and transport only. The native dialog names the exact audience. The app-owned Keychain item is derived from a random reference, the canonical repository, and the selected HTTPS endpoint. SQLite stores the reference, resource and transport in existing settings. Logs and tool evidence contain no bearer value.

The integration must be connected explicitly after starting the app. A connection test reads the configured repository's metadata (REST) or discovers a bounded catalog (MCP). The Keychain item can be replaced within the same scope or removed locally. An expired, invalid or revoked credential stops the connection after a provider rejection. Local removal stops Continuum's access. Revoke the token upstream separately if GitHub should reject it everywhere.

Credentials use the operating system store exclusively. Other platforms return a secure-storage unavailable error. Memory, compaction, workspaces and tool inspection never receive the credential. REST and MCP use separate Keychain audiences. Redirects, proxies and automatic retries are disabled.

The opt-in `disposable_keychain_round_trip` test creates a uniquely named synthetic entry in a separate test service, verifies creation, retrieval and replacement, and deletes it. It requires an accessible macOS Keychain.

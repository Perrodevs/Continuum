# Plugin Manager

1. Open **Plugin Manager** and choose **Test and connect** on **Continuum Reference**.
2. Start a Chat or Agent conversation. Open **Tool Inspector** and select `counter_read`. Review `{}`, then approve the exact call.
3. Repeat with `counter_increment` and `{"amount":2}`. Denying or leaving the proposal to expire leaves the counter unchanged. The counter belongs to the running reference fixture and resets with the app.
4. To configure another already-running local MCP server, enter a name and an address such as `http://127.0.0.1:8765/mcp`. Use a numeric loopback address, explicit unprivileged port and simple path. Select **Test and connect** to contact it and retrieve its tools.
5. Open a tool entry to inspect its input schema. Disconnect, disable or remove the integration to invalidate pending approvals. Reconnecting requires new approvals.

Connections are lazy and must be established again after restart or restore. A configured entry by itself is disconnected. HTTP authentication responses are displayed as authentication required. Neither secrets nor account sign-in are exposed for this release. GitHub, Figma, Browser and Documents have no native adapters.

## 0.5.1 connections

The manager also shows the bundled stdio fixture and GitHub REST or official GitHub MCP. GitHub first requires explicit repository-scoped authorization in a separate native dialog. Test Connection performs actual discovery before marking the integration connected. Disconnect drops the live binding. Revoke local credential also removes the app's Keychain entry. [GitHub setup](GITHUB_INTEGRATION.md)

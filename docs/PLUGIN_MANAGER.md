# Plugin Manager

1. Open **Plugin Manager** and choose **Test and connect** on **Continuum Reference**.
2. Start a Chat or Agent conversation. Open **Tool Inspector** and select `counter_read`. Review `{}`, then approve the exact call.
3. Repeat with `counter_increment` and `{"amount":2}`. Denying or leaving the proposal to expire leaves the counter unchanged. The counter belongs to the running reference fixture and resets with the app.
4. To configure another already-running local MCP server, enter a name and an address such as `http://127.0.0.1:8765/mcp`. Use a numeric loopback address, explicit unprivileged port and simple path. **Save endpoint** stores the configuration locally. **Test and connect** contacts the server and displays supported tools and the number of excluded definitions.
5. Inspect the schema, then select the integration and tool by name in Tool Inspector. Review the destination and exact JSON before choosing **Approve exact call and run**. The inspector displays a bounded result preview and writes a receipt to **Recent tool activity**. The raw arguments and response body are omitted from the receipt.
6. Refresh tools, disconnect, disable or remove the integration to invalidate outstanding approvals. An expired or revoked review shows its status in tool activity. To proceed after reconnection, prepare and approve a fresh proposal.

Connections must be established again after restart or restore. A configured entry by itself is disconnected. The local MCP endpoint is unauthenticated. The GitHub presets have their own native authorization flow. Figma, Browser and Documents have no native adapters.

## 0.5.1 connections

The manager also shows the bundled stdio fixture and GitHub REST or official GitHub MCP. GitHub first requires explicit repository-scoped authorization in a separate native dialog. Test Connection performs actual discovery before marking the integration connected. Disconnect drops the live binding. Revoke local credential also removes the app's Keychain entry. [GitHub setup](GITHUB_INTEGRATION.md)

# Tool architecture

The Rust registry normalizes the existing Agent Core read tools and connected MCP catalogs. Each descriptor has a stable identifier, provider, version, label, capability, effect, permission policy, input schema, output representation and execution limits. Tool identifiers for user-configured endpoints are scoped to that configuration. A disconnected endpoint contributes zero tools.

Workspace and Memory reads delegate to Agent Core, including permission checks and workspace boundaries. Verification and Sandbox descriptors point to existing Agent workflows. The inspector cannot execute them as generic tool calls. Their individual command and file approvals continue to operate in the offline guest workflow.

```mermaid
flowchart LR
  I["User request or @mention"] --> R["Registry and intent ranking"]
  R --> A["Inspector and exact review"]
  A --> P["Schema + scope + one-use approval"]
  P --> B["Existing scoped read or MCP client"]
  P --> V["Existing verification and guest workflow"]
  B --> J["Operation journal and bounded evidence"]
  V --> J
  J --> C["Checkpoint and AutoCompact references"]
```

The registry is initialized lazily from built-in descriptors and live MCP catalogs. The WebView receives compact metadata first. It requests the schema only when the reviewer opens it. MCP results stay in the inspector as inert text and are never passed to a tool dispatcher, stored in memory, or inserted automatically into model prompts. The Agent's existing opt-in model-assisted workspace inspection uses a separate, restricted three-tool schema set through its original budgeted pathway.

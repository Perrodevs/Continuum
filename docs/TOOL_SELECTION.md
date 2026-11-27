# Tool selection

The selector matches explicit stable identifiers first, then ranks a small set of scoped candidates from observable English and Spanish request terms. Workspace inspection, literal search, repository status, project memory, verification and reference-counter requests have deterministic routes. General conversation can return an empty set. Unsupported integration requests identify the missing capability or workspace.

In Chat and Agent, type `@`, filter the menu, then select with the mouse, Arrow keys and Enter, or Tab. Escape closes the menu. Multiple mentions can be kept as removable chips. The stable marker remains in the original objective. The selection record stores the resulting IDs and selection reasons without duplicating conversation text.

A selection creates a recommendation. Use the Tool Inspector to review arguments and submit an exact invocation. Connected MCP schemas are never exposed to the model. The existing Agent opt-in for native read tools may ask a compatible model to choose from at most three relevant workspace read schemas. The selected names are enforced again on returned calls. The existing Agent budget still accounts for schema and result overhead.

This release uses bounded lexical matching. It does not implement embeddings for third-party catalog ranking or automatic routing of ambiguous requests to arbitrary MCP services. A manual mention only changes ranking.

## 0.5.1 ranking and Agent mode

Connected GitHub tools are ranked by explicit mention or repository intent and requested capabilities. For other external catalogs, a bounded fallback ranks names against request terms and offers candidates on ties. External descriptions and schemas are excluded from ranking prompts. Model-assisted external candidate selection and raw external result injection remain deferred.

An Agent inspector is attached directly to the workspace Plan and Act views. Plan permits known read-only tools. Act still uses exact approvals for external changes. Explicit continuation may include a small set of completed or uncertain receipt references from the same session. Receipt tokens are accounted for under `tool_receipts`. Execution state, tool names and checkpoint references cannot authorize another call.

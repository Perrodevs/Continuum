# Agent Recovery

Startup marks unfinished planning and uncertain writes. Inspect the latest checkpoint, journal and proposed change. For an uncertain write, inspect the actual workspace state first. Confirm the change only when the observed result matches its planned outcome. Review divergent files manually, replan from current context or cancel.

Runs retain their original provider and model for audit. A new plan can use a different selected model in the same workspace-bound session. Recovery reuses saved state without replaying operations.

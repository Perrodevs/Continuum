# Agent Recovery

Startup marks unfinished planning and uncertain writes. Inspect the latest checkpoint, journal and proposed change. For an uncertain write, inspect the actual workspace state first. Confirm the change only when the observed result matches its planned outcome. Review divergent files manually, replan from current context or cancel.

Runs retain their original provider and model for audit. A new plan can use a different selected model in the same workspace-bound session. Recovery reuses saved state without replaying operations.

## Partial change sets

After restart, a write in progress enters review. Inspect each current file and compare it to the saved original and proposed hashes. Confirm a matching uncertain file individually when applicable, or close review to discard unapplied approvals. A previously applied edit can be reversed with a new proposal if its observed hash still matches. Keep newly created files under manual review. An abrupt exit can leave hidden staging artifacts, recorded by hint for manual inspection. Uncertain execution is never replayed. No command execution backend is enabled.

Prepared sandbox inputs are volatile. A process restart drops them, so recovery starts without a prepared copy and never retries the command. The journal preserves preparation and explicit discard outcomes. Interrupted real guest sessions require runtime probing and cleanup evidence before the app can offer any resume workflow.

The real developer fixture verified the recorded calculator result and checkpoint after reopening a disposable SQLite database. No tests were replayed. Runtime crash recovery for an application-owned guest has not been established.

## Runtime crash recovery

On reopen, consumed in-flight operations become interrupted and unused approvals are revoked. Partial output remains available. An operation-specific helper receipt attests guest shutdown and allows removal of the owned scratch directory. Without that receipt, remaining scratch blocks new starts pending review. No operation is replayed.

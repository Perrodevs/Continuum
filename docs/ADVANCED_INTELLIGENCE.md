# Continuum 0.6.0 Alpha · Advanced Intelligence

Architecture proposal, 2026-11-27. Start from the validated local workflows in the 0.5.1 Connected Intelligence baseline. Authenticated GitHub REST/MCP and final native integration validation are scheduled for Project Genesis — Final Validation in 0.9.1. Build and test 0.6.0 using approved workspaces, local reference tools and the offline guest.

## Hardware and scheduling

The development host reports Apple M5 Pro, 15 CPU cores and 24 GiB of unified memory. LM Studio lists Qwen3.5 9B at 5.98 GB on disk and an existing embedding model at 84.11 MB. Disk size is inventory information. Use measured memory pressure, provider load estimates, swap deltas and guest allocation for runtime decisions. Validation 002 supplies an initial reference point of 6.44 s for one Qwen plan at 8,192 tokens. [Performance evidence](PERFORMANCE.md#051--tool-intelligence-validation-002)

Start with the model already chosen by the user and an 8,192-token configured context, clamped to the observed model/provider limit. Reuse the existing generation slot and one-guest concurrency limit. Measure one inference request, one approved guest command, and the transition between them with the existing 1,024 MiB guest default. Keep different role prompts on the same loaded model where practical. On elevated memory pressure or unknown fit for an additional load, pause at a safe boundary and show the reason. A later automatic loading path can act on explicitly approved local models after fit and lifecycle tests pass. [Current sandbox limits](../src-tauri/src/execution/sandbox.rs) · [Generation guards](../src-tauri/src/chat.rs)

## Model routing

Add a routing policy above the existing provider adapters, shared by Chat and Agent. Inputs are the user choice, role and task requirements, installed and loaded models, provider capabilities, effective context, resource estimates and recent verified outcomes. Record the selected model and concise observable reasons with each run. Keep capability claims tri-state (available, unavailable, unknown) and their provenance visible.

1. Apply hard constraints for requested capabilities, effective context and user-approved model/provider scope. Route only to verified capabilities for native tool calls and structured output.
2. Prefer the active model if it satisfies the requirements. Rank other eligible installed models by verified task fit, loading cost and then a stable tie-breaker.
3. Ask for a manual choice or use the existing validated planning path when there is no eligible route. Recalculate context budget on every authorized switch. Retain the original objective, checkpoint and prior decisions.

Evaluation can include general-purpose, coding-specialized and reasoning-specialized candidates if they are installed and approved for use. The first release slice can validate routing with deterministic fixtures and the existing Qwen installation. [Provider metadata](../src-tauri/src/provider.rs) · [Context budgeting](CONTEXT_ENGINE.md)

## Specialized roles and bounded Goal Mode

Use the existing dependency graph as the source of task state. A single coordinator dispatches role-specific steps with a scoped input, explicit criterion, source hashes and evidence IDs. Architect drafts a plan. Developer proposes structured edits. Tester proposes the checks and reads the receipts. Reviewer inspects requirements, actual outputs and the reviewed file versions. Begin with sequential role handoffs and add concurrency only after resource, cancellation and recovery tests justify it.

Goal Mode starts from a reviewed objective and limits for elapsed time, model requests, context use, proposed operations and correction attempts. Persist progress with each state transition. Suggested states are planning, awaiting approval, executing, verifying, paused, needs review and complete. A repeated result, exhausted budget, lost workspace access or ambiguous side effect stops advancement and leaves an inspectable checkpoint. Use the existing journal and recovery logic to recover from interruption. Resume verifies current input hashes and needs fresh approvals for new writes or commands. [Agent tasks](../src-tauri/src/agent_tasks.rs) · [Continuity](CONTINUITY_ENGINE.md)

All roles submit proposals through the existing permission gates. File edits retain exact diff/approval binding, command execution stays inside the offline VM, and tool results enter downstream prompts as bounded evidence with provenance. The independent reviewer uses Verification Engine receipts pinned to reviewed file hashes. Goal completion requires all mandatory checks and any required human review. [Verification](VERIFICATION_ENGINE.md) · [Tool security](TOOL_SECURITY.md)

## Delivery gates

| Slice | Evidence required to advance |
| --- | --- |
| 1. Routing and admission | Deterministic routing, effective budget enforcement, manual override, unavailable capabilities, memory-pressure pause and cancellation. Fixtures plus one supervised Qwen run at 8,192 tokens. |
| 2. Sequential role handoffs | Durable task/role transitions, narrow context transfer, approval binding, stale-evidence checks and crash recovery without replay. |
| 3. Bounded Goal Mode | Independent verification gates, safe stops for repeated outcomes and exhausted budgets, native recovery on disposable data, and measured time, memory and token use. |

Keep Project Genesis paused during implementation. A separately authorized Genesis 009 can compare the same task, budget, reviewed snapshots and independent verification across available models in disposable clones. Record failures alongside passes. Final-release validation, including the deferred 0.5.1 GitHub and native checks, belongs to 0.9.1. [Roadmap](../ROADMAP.md) · [Technical debt](TECHNICAL_DEBT.md)

## Implemented slice in 0.6.0 Alpha

Goal Mode is available inside an approved Agent workspace. A user supplies an objective, acceptance criteria and up to four visible source files. The coordinator persists scoped file identities and hashes, routes each of four sequential role requests through a loaded local model, validates role JSON, and records the handoffs and checkpoints in SQLite. The interface exposes actual state, requests, token reservations, model and queue metrics, and the evidence required for final review.

Use **Run next role** to advance one stage. Model outputs remain advisory. For a coding objective, use the existing Agent review, file and Sandbox workflows and attach that run before Tester. Goal completion requires independently confirmed criteria and the current Verification Engine report when linked evidence is required. The initial slice does not translate developer suggestions into file proposals or dispatch commands. [Orchestration](AGENT_ORCHESTRATION.md) · [Goal Mode](GOAL_MODE.md)

The route supports loaded local LM Studio or Ollama, an optional per-role assignment and an explicit fallback to the goal model. Capability claims remain distinct from successful observations. Resource admission shares the existing generation slot, refuses elevated memory pressure, and coordinates with the offline guest. [Routing](MODEL_ROUTING.md) · [Resources](RESOURCE_MANAGEMENT.md)

Genesis 009 remains a future supervised experiment. Version 0.7.0 can layer user-configured communication style over the role prompts and presentation. Keep approval policies, contracts, resource limits and verification rules outside personality settings.

# Agent orchestration

The coordinator creates a four-role dependency chain. Architect prepares a plan. Developer proposes bounded changes or observations. Tester proposes verification. Reviewer identifies coverage gaps and recommends review or acceptance. Each stage has a distinct JSON contract, a bounded prompt and the same read-only authority. New stages can run only after all earlier roles have a completed receipt.

Prompts include the immutable objective and acceptance criteria, the hashes of selected sources, bounded excerpts and small summaries and items from prior role outputs. Architect can retrieve up to two applicable memories through the existing opt-in policy. Role notes and sources are untrusted. The model has no tool dispatch or permission interface. AutoCompact retains a reference to the durable goal and its receipts without embedding entire transcripts or outputs.

Migration 012 creates the goal and role-attempt tables. Work moves through queued and running before a handoff is saved and checkpointed. Pause or cancel updates the step and journal and signals the inference request. Crash recovery marks queued or running work interrupted. Resume is explicit and validates the workspace and selected source hashes. A fresh receipt records any new attempt. Backup restore follows the same interruption rules.

Agent Core remains the entry point for file proposals, exact diffs, permissions, and offline execution. A goal can link a manually selected Agent run in the same workspace and session. Goal Mode consumes the Verification Engine's current result before finalizing a linked or required run. Role advice has no mutation or command authority.

## Review during Genesis Benchmark

The shared Goal definition binds the original objective, criteria, scoped source identities and hashes. Each role reads that same definition and gets its own small instructions, bounded source excerpts and at most two items from each completed handoff. Linked verification is represented by its run and current evidence status. The runner does not copy conversation transcripts between roles. Goal receipts now report context assembly in microseconds separately from queue and inference time. This remains read-only orchestration.

# Continuity Engine architecture

The [canonical architecture](../ARCHITECTURE.md) describes the application layers. For 0.4.0, the planning path is Agent drawer → workspace authorization → context allocation → bounded source retrieval → provider → plan admission → proposal review. Attempt metadata belongs to the planning run and source references include the original line range and digest. Executable actions remain in the journal and approval engine. The [planning](AGENT_PLANNING.md), [context](CONTEXT_ENGINE.md), and [recovery](CONTINUITY_ENGINE.md) notes describe these boundaries.

# Memory architecture

| Layer | Storage / behavior |
| --- | --- |
| L1 Working | Per-request composition. Persisted breakdown records what fit and the memory IDs actually sent. |
| L2 Session | Conversations, original messages, assistant attempts, model and provider identities, timestamps, usage and local workspace audit rows. |
| L3 Project | Typed, workspace-scoped notes and planning tasks. |
| L4 Long-term | Personal notes, conventions, preferences and optional approved pins. |
| L5 Recovery | Structured checkpoint snapshots, interruption markers and recovery dispositions. |

Schema 3 enriches memory records with category, source reference, creation time, importance, verification and topic key. Related links are restricted to the same scope. Identical normalized bodies within one scope are rejected. Records with the same category and topic and different bodies are potential contradictions, visible for review. Disputed records and unresolved topic collisions are omitted from automatic context. Existing records retain their original text and provenance, with conservative default metadata.

Opt-in FTS5 retrieval ranks query keywords with importance, recent dates and verification. Project sessions search only that project; personal sessions search personal records. Personal pins can be shared across sessions when enabled. Optional semantic retrieval uses a configured LM Studio embedding model on loopback. It ranks up to 16 in-scope candidates by cosine similarity and verifies each selected record's scope and digest before using it. Keyword retrieval remains available on an embedding failure.

Memory IDs and digests distinguish records sent in a request from records merely stored. Edited or deleted memory bodies are not retained in a hidden request archive. Original conversation records remain authoritative. See [Context Engine](CONTEXT_ENGINE.md) and [Backup and restore](BACKUP_RESTORE.md).

[LM Studio embeddings API](https://lmstudio.ai/docs/developer/openai-compat/embeddings)

## Revisions and scope validation in 0.2.1

Migration 004 indexes normalized body digests per scope and adds revisions for content, source, verification and pin changes. Explicit removal purges revisions and retires the numeric ID. Context telemetry can distinguish a revised or retired record from an invalid reference. Pins and verified high-priority requirements are budgeted before task text and recent conversation. Their content is quoted as untrusted reference material.

## Automatic Memory Engine in 0.8.1

Migration 014 adds a per-record context-recall setting and source-linked persistence receipts alongside existing memories. Revisions retain superseded content by stable record ID. User assertions remain distinct from independently verified evidence. Model-assisted quotations need review before context recall. Personal capture can run without a workspace. Project capture binds to the current readable workspace. Deletion purges indexed content, revisions and receipts while the original session history retains its own lifecycle. [Engine](AUTOMATIC_MEMORY_ENGINE.md) · [Privacy](MEMORY_PRIVACY.md) · [Validation](MEMORY_VALIDATION_002.md)

## Source retirement in 0.8.2

Schema 015 records the IDs of source turns when a memory is deleted. It retains no second copy of deleted content or hash. Retired source messages remain visible in Conversation history and cannot recreate a permanent memory through a deictic request or a delayed classifier result. A fresh, explicit restatement is a new source. [Reliability audit](MEMORY_RELIABILITY_003.md)

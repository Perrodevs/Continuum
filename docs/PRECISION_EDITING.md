# Precision editing

The Agent accepts a version 1 precision_edit action for one visible workspace-relative path. Its expected field contains the SHA-256 of the original UTF-8 bytes, or the literal absent for one create_file instruction. The action carries a reason and one to twelve edits. On an exact single-file verification correction the constrained schema pins the path and the previously applied hash. The backend repeats the checks even when the provider lacks constrained decoding.

| Operation | Inputs in addition to op |
| --- | --- |
| replace_exact | anchor, text |
| insert_before or insert_after | anchor, text |
| replace_range | first, last, anchor, text |
| delete_range | first, last, anchor |
| create_file | text |

Ranges are inclusive and one-based. Their anchors include the original line terminators. The engine resolves every instruction against the same preimage, detects overlapping occurrences even within one anchor, rejects intersecting references and ambiguous insertion points, and constructs the candidate from the end of the original towards its beginning. UTF-8, an existing byte-order mark, and consistent LF or CRLF are preserved. Mixed endings are rejected. The workspace text ceiling is 96 KiB. Legacy edit and patch proposals remain readable. Corrections following failed verification accept only precision edits for the prior applied file.

Validation constructs a proposal in a single SQLite transaction. The existing preview derives the diff from its before/after bytes. Applying it still requires Act, current permissions, the exact approval and unchanged bytes. The inspector shows the stored instructions, hashes, diff and proposal state. The observed hash records the last inspection or application. A separate command review must bind the new snapshot before verification. Static evidence, runtime evidence and independent review retain their existing roles.

When a scoped correction contains a mixture of well-formed and malformed instructions, a bounded schema repair can request only the malformed slots. The backend retains the envelope and other slots and validates the resulting batch from scratch. A correct shape does not establish matching anchors, semantic correctness or permission. An invalid envelope or completely malformed batch can require a fresh proposal. In-progress repair slots are transient. The planning attempt and failure remain durable.

Schema 010 stores accepted operations in the existing plan JSON. Compaction keeps the run and proposal references, hashes, approvals, evidence and batch count. Reopening a plan reconstructs the diff from stored bytes without executing it. See [source inspection](SOURCE_INTELLIGENCE.md) and [Verification Engine](VERIFICATION_ENGINE.md).

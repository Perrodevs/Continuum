# Memory reliability and privacy · 0.8.2

## Source and deletion audit

The 0.8.1 baseline kept its Chat history as a separate layer. An indirect “remember this” instruction could re-read a retained turn after its memory was deleted from another conversation or from Memory Core. A classifier result could also arrive after the source had been forgotten.

Automatic writes now check the original user turn, its conversation and its retirement status. Source-dependent receipts point to the actual quoted turn. The commit-time check also applies to a classifier that started before deletion. Migration 015 retains only IDs of linked retired messages while their history exists. It adds no deleted content or content hashes. SQLite applies this rule to memory deletion and retention cleanup before related receipts disappear. The underlying Chat messages remain available under Chat retention. A new explicit request containing the fact can save it again after deletion. A manual deletion in the wrong scope or of an already missing record reports failure.

Basic color preferences match across supported English and Spanish aliases without adding duplicate records or false supersessions. A real supported update keeps the record ID and the earlier revision. Selected speculative cues prevent automatic capture of a role-play claim. These rules cover known bounded patterns and preserve model-assisted review for uncertain suggestions.

## External disclosure

The same approval binding checks external arguments before a proposal and immediately before execution. The guard compares normalized words and identifiable facts from personal, restricted and automatically sourced memories and their revisions. It handles punctuation and accent changes, words split across nested fields, object keys, numeric scalars and color preferences paraphrased with supported bilingual aliases. Named fixtures and access codes in these tests are fictional. A pending reference-tool approval becomes insufficient when its payload is subsequently classified as private.

This is a deterministic lexical check. It does not claim to understand every paraphrase or correlation. Transformed facts with no recognizable identifiers can escape a lexical guard. Unrelated text that happens to use protected identifiers can require review. Continuum still withholds automatic memory injection from external integrations and gives an approval action no separate authority to disclose memory.

## Independent checks

- One fixed retrieval matrix covers 15 cases, including bilingual recall, superseded and missing values, restricted records and both directions of cross-project isolation.
- Deletion fixtures cover a cross-thread forget with two database opens, a late classifier commit, deictic provenance, authority to restate a fact explicitly and a wrong-scope deletion.
- Disclosure fixtures cover six restricted variants and four unrelated controls, plus proposal and execution revalidation through the built-in reference integration.
- Credential fixtures exercise Unicode compatibility characters, zero-width separators and standard secret markers. Journal UUIDs and SHA digests remain distinct from labeled credentials.

```sh
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked automatic_memory::tests
```

The existing real-model Memory Validation 002 fixture remains a separate check. It runs its own disposable profile and does not use the owner’s conversation database.

The targeted run passed 10 regular tests, including the 15-case retrieval matrix and external approval revalidation. The full suite passed 166 Rust tests. The Qwen3.5 9B repeat was deferred when macOS reported pressure level 2 and LM Studio estimated 7.79 GiB for the alternate model at 4,096 tokens. The existing workload remained undisturbed and no additional model was downloaded.

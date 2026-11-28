# Memory Validation 002

**Status** · PARTIAL for complete milestone coverage. The acceptance fixture and native memory smoke test passed. Live switching to a second model remains open.

## Root cause

The previous Chat path selected tools, saved the user message and asked the model to reply. A heuristic treated memory keywords as project recall. An unscoped session had no project tool available. Neither route invoked the personal memory transaction. Conversational acknowledgment could therefore coexist with zero records. Supported remember commands now stop tool selection, enter the local transaction and return only the application-owned outcome.

## Real model and independent checks

Run against the already loaded LM Studio `qwen2.5-coder-7b-instruct` with an 8,192-token provider window and a 3,072-token app limit. The fixture creates its own SQLite file, supplies 50 fictional user turns to real Chat inference, reopens the file twice and asks three additional cross-conversation recall questions. A fixed set of expected durable strings is built independently of model output.

```sh
CONTINUUM_MEMORY_VALIDATION_MODEL=qwen2.5-coder-7b-instruct \
  cargo test --locked --manifest-path src-tauri/Cargo.toml \
  automatic_memory::tests::memory_validation_002_live -- --ignored --exact --nocapture
```

| Check | Result |
| --- | --- |
| Main session | 50 actual provider completions and 100 retained messages |
| Automatic compaction | 28 persistent versions, exceeding the target of five |
| Expected and stored active facts | 20/20 with zero extra active records or duplicates |
| Extraction on this corpus | Precision 20/20 and recall 20/20 |
| Model-assisted candidate | One exact quotation held for review. It did not become an active fact. |
| Cross-conversation check | 3/3. Current blue preference, user as the creator of fictional Bluejay, and unknown password. |
| Persistence | Two SQLite close/reopen cycles during real inference and two separate native process restarts. |
| Main-sequence latency and token use | Median first visible content 455 ms. Total test time 25.37 s including three follow-up checks. Main turns reported 39,647 input and 150 output tokens. Local estimated input totaled 101,201. |

The first run exposed attribution ambiguity when the model repeated a first-person quotation. The corrected context states whose words are quoted and verifies the exact `USER`/ `ASSISTANT`/ `UNKNOWN` result independently. The model did not label itself as creator after the correction. The small synthetic fixture does not establish accuracy on arbitrary wording or external routing. The second installed model, Qwen3.5 9B, was estimated at 7.79 GiB for 4,096 tokens while host memory was about 28% free with the baseline model loaded. It was not loaded alongside the baseline. No additional model was downloaded.

## Native and deterministic gates

- The signed test app used the distinct `dev.posho.continuum.memoryvalidation` identifier and printed the disposable path before startup. In unscoped Chat, a Spanish remember request produced “Memoria actualizada” and a matching backend status. Memory Core showed the exact fictional record, its original message and a committed receipt. Automatic memory was off initially and was enabled only for this profile. After the first restart, a new conversation recovered Faro Ámbar through the loaded model. After the second restart the record and answer still appeared. A disposable database snapshot independently confirmed one record, one receipt and one context run referencing memory.
- Disposable database tests verify a blocked receipt write rolls back the new record while retaining the user's turn and displaying failure. They also cover duplicate matching, supersession, deletion of revisions and receipts, personal scope, two independent projects, permission revocation, local recall toggles and rejected external arguments.
- Backup and restore checks used actual schema 013 disposable databases. The app's migration path made a safety backup. Foreign-key, FTS5 and integrity checks passed with legacy history and memory preserved on schema 014.
- 158 regular Rust tests, 14 frontend tests, formatting, strict Clippy, Gitleaks and the ad-hoc signed Apple Silicon production build passed. Nine real VM scenarios passed together. The report and evidence scenario initially failed because a canonical execution UUID triggered credential filtering. The corrected classifier preserved that identifier and the full affected scenario passed in a separate rerun. The user profile was not opened. Real authenticated GitHub or remote MCP verification remains deferred to the existing 0.9.1 scope. No experiment branches or artifacts were published.

The fixture scores extraction against active, deterministic records. Suggested content, historical revisions, and ordinary user messages are separate evidence. Unknown recall was sampled once. Future reliability runs should use a broader reserved bilingual corpus with ambiguous intents, entity conflicts and negative disclosures.

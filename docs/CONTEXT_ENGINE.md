# Context Engine

The backend builds an estimated input budget before dispatching a chat request. It accounts for system instructions, the newest user turn, task state, memories, compacted excerpts and a bounded recent conversation suffix. Attachments and tool results contribute zero in this Alpha because those inputs are unavailable. Raw conversation turns and earlier regeneration attempts remain in SQLite.

Each request stores its estimated breakdown, configured/effective limit, reserved output, omitted history count, pressure stage, included memory IDs with SHA-256 digests, and any applied compaction. LM Studio and Ollama counters are stored separately when present; an estimate of visible output is available otherwise. The Context Inspector is opened from the footer and provides a per-attempt breakdown and compaction history. Exact tokenizer or server template accounting is pending.

The warning, preparation and compaction thresholds default to 70%, 85% and 95% and can be changed in Settings. The percentage is calculated from estimated eligible input before trimming plus output reserve. The newest user message and explicit system instructions must fit the hard budget. Recent history is trimmed in order. An oversized mandatory prompt fails before streaming.

Compaction saves versioned, extractive source snippets and groups matching excerpts under labels for objectives, requirements, decisions, files, completion, tests, unresolved errors and next actions. It does not infer facts or mark work complete. The checklist remains a separate durable record. Versions have a SHA-256 digest and are checked against exact original message excerpts before use. The user can inspect source message IDs. A failed compaction write rolls back the new turn and leaves prior versions intact. Coverage depends on what the session actually recorded.

The model setting is user-configurable up to 1,048,576 tokens. The backend clamps the working limit to reliable lower provider metadata when available. Loaded LM Studio limits take precedence over the advertised model maximum. A compatible endpoint with unknown metadata keeps the manual limit.

[LM Studio model metadata](https://lmstudio.ai/docs/developer/rest/list)

The optional output reserve is limited to half of the effective context window. Reasoning models may consume most of this reserve before emitting a visible answer. The inspector shows the reserve and the output counts separately.

## Tokenizer-aware budgeting

The counted path uses an optional locally bound Hugging Face encoder and a separate estimated formatting allowance. The assembled prompt is checked against the budget again before dispatch. Context is previewed against the active model when switched. The preview does not create summaries, messages or user-visible history. Reported input usage is compared with the original pre-request count. See [Tokenizer Engine](TOKENIZER_ENGINE.md).

## 0.4.0 Agent planning budget

Agent Plan and Chat share the effective capacity and output-reservation rules. Chat keeps its existing history and compaction behavior. The Agent planner provides a separate ledger for the objective, system instructions, plan schema, workspace metadata, source, selected memory, prior evidence, native results, and correction feedback. It reserves model output and a safety margin before admitting optional material. A final request estimate includes message formatting. Provider-reported generation usage is stored separately because estimates can differ materially from the server's count.

Agent prioritizes named paths and ranks a bounded set of related indexed paths. It presents whole-line excerpts with an inclusive range, total line count, and source hash. The read-only range tool supports additional requests of up to 64 lines and 3,200 bytes, within the existing 96 KiB text-file limit. Repeated tool calls and already represented files are omitted. Native inspection has a separate request budget for tool definitions. Oversized native responses can be omitted without dropping the whole plan. Lexical matching is deliberately simple. A syntax-aware code index and support for reading files beyond the current text ceiling remain open.

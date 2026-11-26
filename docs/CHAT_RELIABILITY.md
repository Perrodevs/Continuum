# Chat reliability

The earlier Qwen configuration sometimes used its output budget without producing visible content. The updated decoder keeps reasoning and tool-call signals out of assistant text, handles text and usage in the same frame, and preserves trailing data at EOF. Empty, tool-only, filtered and limited completions store a diagnostic. A partial answer remains in history. Cancellation keeps its own status.

LM Studio Chat disables reasoning when the selected model advertises that capability. This is a behavior change for eligible models. Other endpoints retain their default model behavior. See [provider compatibility](MODEL_COMPATIBILITY.md) for live results.

# Model compatibility

LM Studio and generic loopback OpenAI-compatible endpoints receive schema instructions in the prompt. LM Studio planning requests disable reasoning output so the plan can be validated from visible response text. Ollama receives the JSON schema through its native chat format. Rust validates response structure, arguments, budget and operation limits.

Enable native read tools for a supported model. LM Studio and Ollama must advertise the capability in their provider metadata. One bounded round accepts up to four calls, validates them against the read-only registry and injects the results as untrusted tool-role messages. If native capability is unavailable or unknown, use the structured planning option. Write and terminal operations are never exposed as native calls.

Qwen3.5 9B on LM Studio has a live calculator fixture in both structured-only and native-read configurations. Ollama and compatible endpoints have live chat regression coverage. Ollama's Agent Plan and native tool behavior are covered by request/parser logic and fixtures, and still need a live Agent run on a suitable model. The generic compatible adapter does not advertise tool capability.

Provider protocol references: [LM Studio tool use](https://lmstudio.ai/docs/developer/openai-compat/tools) and [Ollama tool calling](https://docs.ollama.com/capabilities/tool-calling).

## Observed in 0.3.1 Alpha

| Endpoint and installed model | Chat streaming | Agent planning | Native Agent tools |
| --- | --- | --- | --- |
| LM Studio · Qwen3.5 9B | Five consecutive visible answers; history and model-switch regression passed | Two-file calculator passed | Read-only call, result injection and journal verified live |
| Ollama · SmolLM2 135M | Visible text and cancellation verified; output-limit handling preserves partial text | This model returned an invalid structured plan; rejected | Metadata advertised no support |
| Local OpenAI-compatible | Chat streamed via the Ollama compatibility endpoint | Qwen through the generic LM Studio URL timed out in the bounded test | Capability unknown; native calls disabled |

These results describe the installed models and tested endpoints. No additional model was downloaded.

## 0.3.2 Sandbox Engine regression

| Tested endpoint | Observed |
| --- | --- |
| LM Studio · Qwen3.5 9B | Chat streaming, native read tool, structured two-file plan, approval, application and no replay after reopen |
| Ollama · SmolLM2 135M | Chat streaming and cancellation |
| Ollama local OpenAI-compatible endpoint · SmolLM2 135M | Chat streaming |

The combined Chat fixture passed in 4.22 s and the native read calculator in 3.69 s. Grouped planning took 7.34 s. The calculator command remained blocked. The 0.3.1 Agent planning limitations for the alternate endpoints were retained and were not requalified by this Chat test.

## Runtime Integration provider observations

LM Studio Qwen3.5 9B produced a valid two-file calculator and command after two rejected plans. One Qwen test and eight independent checks passed inside the integrated guest. Repeated model runs remained variable. Some proposals were rejected before execution and one returned four tests, which passed alongside the eight acceptance cases. The real Chat fixture again verified discovery, streaming and cancellation across LM Studio, Ollama SmolLM2 and its local OpenAI-compatible endpoint. Native read tool support and model-switch behavior retain prior verification and were not remeasured in that fixture.

## Runtime Expansion

Agent planning can retry once for recognized structural or output-limit failures within its original deadline and context budget. It sends bounded validation guidance and no raw rejected output. A valid plan can still omit a requested operation. Review the proposed actions before applying them.

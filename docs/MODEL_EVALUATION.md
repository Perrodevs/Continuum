# Local model evaluation

## Coding and routing profiles

Coding measures strict compilation, offline behavioral assertions, mutation detection, exact reviewed edits, requests to verified completion, context and wall time. Routing should use a separate labeled corpus of task difficulty, capability needs, deterministic-only tasks and abstentions. Measure confusion by class, misroutes, false routing when deterministic work suffices, latency and resource pressure. Preserve explicit model selection and one active inference request. No candidates were loaded for routing.

| Task class | Capability to evaluate |
| --- | --- |
| Path and hash checks, exact approval, fixture selection | Deterministic logic |
| Simple classification, tool selection, context retrieval | Precision, abstention and bounded latency |
| Moderate reasoning and complex planning | Structured output, context and requirements coverage |
| Code generation and surgical correction | Source awareness, reviewable edits and mandatory checks |
| Independent review | Evidence interpretation, missed regressions and uncertainty |

## Published candidates

- **Qwen3.5 9B** is the existing local baseline. LM Studio showed one loaded 4-bit MLX safetensors variant with an 8,192-token context and one parallel request. Its 5.98 GB installation size is not process memory.
- **Coding-specialized 7–9B** is a future comparison category. Select and pin a concrete release before judging compatibility or quality.
- **Coder LFM3 1.7B** publishes MLX safetensors and Q4_K_M GGUF under LFM Open License v1.0. The card describes a small training and held-out corpus, trivial smoke functions where the base matched, and no benchmark suite. It cites mlx-lm 0.32.2 or later and a recent llama.cpp conversion/runtime. [Model card](https://huggingface.co/AJ-Gonzalez/coder-lfm3-1.7b)
- **Coder LFM3 1.7B K3.1 Pro** publishes MLX and approximately 1.1 GB Q4_K_M GGUF. Its card discusses template-dependent reasoning overhead, short decode samples and commercial limits on the base license. Verify the license and upstream data terms before redistribution. [Model card](https://huggingface.co/AJ-Gonzalez/coder-lfm3-1.7b-k3.1-pro)
- **Rooster RWKV7 1.5B** publishes Apache-2.0-tagged GGUF Q4_K_M/Q6_K and 4-bit MLX. The author reports a HumanEval+ decline from 0.329 to 0.195 after adaptation. Treat this as an exploratory routing candidate. LM Studio compatibility and classification performance are unverified. [Model card](https://huggingface.co/AJ-Gonzalez/rooster-coder-rwkv7-1.5b)
- **LoNE** is an upstream attempt to target Apple Neural Engine for LFM3 inference. Runtime and format compatibility on this machine are unverified. [Upstream repository](https://github.com/AJ-Gonzalez/LoNE)

Run future comparisons after authorization. Pin weight, tokenizer, template, inference runtime, actual context, hardware, sampling and effective cache formats. For GGUF, compare Q4_K_M and a higher quantization only where supported. Compare F16 and another documented KV configuration on the same workload and record prefill, decode, quality and measured memory. Treat MLX, llama.cpp and ANE as separate runtime measurements. Never read disk sizes as peak unified memory.

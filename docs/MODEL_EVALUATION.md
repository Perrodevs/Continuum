# Local model evaluation

## Coding and routing profiles

Coding measures strict compilation, offline behavioral assertions, mutation detection, exact reviewed edits, requests to verified completion, context and wall time. Routing should use a separate labeled corpus of task difficulty, capability needs, deterministic-only tasks and abstentions. Measure confusion by class, misroutes, false routing when deterministic work suffices, latency and resource pressure. Preserve explicit model selection and one active inference request. The initial 0.6.1 inventory review did not load routing candidates.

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

## 0.6.2 local inventory and comparison candidate

| Installed artifact | Provider | Architecture and format | Observed limits |
| --- | --- | --- | --- |
| Qwen3.5 9B | LM Studio | qwen3_5, MLX safetensors, 4-bit affine, 5.98 GB files | Advertises 262,144 context. Loaded at 8,192 for the benchmark. |
| SmolLM2 135M, Ollama digest prefix `9077fe9d2ae1` | Ollama | Llama-family GGUF, F16, 270 MB | Provider model metadata shows 8,192 context. Routing-only candidate. |
| Nomic Embed Text v1.5 | LM Studio | Nomic BERT, GGUF Q4_K_M, 84.1 MB | Embedding-only, 2,048 context. |

No coding-specialized model in the requested size range was installed. Recommended comparison artifact is [Qwen2.5-Coder-7B-Instruct Q4_K_M](https://huggingface.co/Qwen/Qwen2.5-Coder-7B-Instruct-GGUF/blob/main/qwen2.5-coder-7b-instruct-q4_k_m.gguf), 4.68 GB, SHA-256 `509287f78cb4d4cf6b3843734733b914b2c158e43e22a7f4bf5e963800894d3c`. The [official model card](https://huggingface.co/Qwen/Qwen2.5-Coder-7B-Instruct-GGUF) specifies Apache-2.0 and documents llama.cpp compatibility. The local LM Studio llama.cpp backend is available. This specific artifact remains untested locally. It provides a similarly sized, coding-specialized instruction model with a traceable upstream artifact.

Budget roughly 6–8 GiB unified memory for one loaded instance at 8,192 context as a planning estimate. The raw F16 K/V tensor estimate is about 448 MiB using the published 28 layers, four K/V heads and 128-dimensional heads. Runtime buffers, implementation and actual Metal allocations can change the result. Compare model and runtime together first, then isolate inference runtime in separate matched trials. [Published architecture](https://huggingface.co/Qwen/Qwen2.5-Coder-7B-Instruct/raw/main/config.json)

Boardy's LFM suggestions remain routing hypotheses. The first [LFM3 1.7B model card](https://huggingface.co/AJ-Gonzalez/coder-lfm3-1.7b) reports MLX and Q4_K_M GGUF, LFM Open License v1.0 and trivial code smoke tests. The [K3.1 Pro card](https://huggingface.co/AJ-Gonzalez/coder-lfm3-1.7b-k3.1-pro) documents its 1.1 GB Q4_K_M, reasoning template, MLX export and license limits. Neither publishes this routing evaluation. [Rooster RWKV7](https://huggingface.co/AJ-Gonzalez/rooster-coder-rwkv7-1.5b) reports a HumanEval+ decline and remains exploratory. [LoNE](https://github.com/AJ-Gonzalez/LoNE) uses Core ML and ANE-targeted graphs for LFM3 and LFM2.5, with its own conversion and precision constraints. The repository code uses Apache-2.0. Its weights carry their respective licenses. Local runtime integration is deferred.

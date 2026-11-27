# Genesis 009 · Supervised model comparison

Status **COMPLETE** for the final Genesis 009 evaluation. The independent evaluator audit, third matched Qwen trial and balanced deployment comparison are complete. The SmolLM2 result remains a separate routing evaluation.

The worker retained the original developmental fixtures, exact Qwen weight SHA-256, 4-bit MLX, 8,192 loaded context, single-slot dispatch, approval binding and verifier settings. Alternative configurations require their own model and backend provenance. Keep coding and routing outcomes separate and never apply experimental changes to the production checkout.

The repeat closed all 28 cells. First and final verified rates were 2/14 with literal anchors and 3/14 with hash binding. Two historical evaluator defects were reproduced and excluded from model attribution. The replacement holdout was qualified, frozen and kept separate from prompt development. [Baseline repeat](../SURGICAL_EDIT_COMPARISON.md) · [Qualification manifest](../../benchmarks/genesis-v1.1/qualification.json)

For the coding deployment comparison, pin the official Qwen2.5-Coder-7B-Instruct Q4_K_M GGUF by SHA-256, verify the loaded context and runtime, use exactly the qualified development tasks and separately frozen evaluation set, and record backend differences and resource pressure. Keep independent lab supervision and exact per-operation approvals. [Artifact and procedure](../MODEL_EVALUATION.md)

## Qualified Qwen holdout

The v1.1 standard strategy verified 2/5 at its first attempt and 2/5 after the bounded correction stage. All five evaluator controls had already passed qualification. The three failed tasks remained model outcomes with separate compiler, semantic and runtime receipts. One identical model reproposal was explicitly reviewed and independently rerun in a new workspace. Restarting the worker retained the same five terminal cells and 18 guest execution IDs. Holdout results were excluded from prompt and configuration changes. [Evidence](../benchmarks/genesis-v1.1-held-out.json)

## Final evaluation checkpoint · 2026-11-27

The owner authorized the official Qwen2.5-Coder-7B-Instruct Q4_K_M artifact. The independent evaluator audit qualified 16 frozen development evaluators with reference and negative controls. The audit made 80 distinct guest executions, including the compiler diagnostic and supplemental controls. Both preserved passing S04 candidate hashes also passed a separately added null-case test. Original evidence and holdout definitions remain frozen. [Method](GENESIS_009_FINAL_METHOD.md) · [Audit JSON](../benchmarks/genesis-009-final-audit.json) · [S04 adjudication](../benchmarks/genesis-009-final-s04.json)

| Matched Qwen run | Literal first | Literal final | Hash-bound first | Hash-bound final |
| --- | ---: | ---: | ---: | ---: |
| Original frozen report | 2/14 | 3/14 | 5/14 | 9/14 |
| First repeat, frozen report | 2/14 | 2/14 | 3/14 | 3/14 |
| Third run | 3/14 | 3/14 | 2/14 | 6/14 |
| All clean observations after two replacements | 7/42 | 8/42 | 11/42 | 18/42 |

An infrastructure-rejected observation in each of the first two hash-bound runs was omitted from the clean totals. A separate replacement run verified S02 and failed C03. Each mechanism now has three clean observations on each of the same 14 tasks. Literal editing was consistently successful on one task, intermittent on five and consistently unsuccessful on eight. Hash-bound editing was consistently successful on one, intermittent on ten and consistently unsuccessful on three. The direction of the final-rate advantage repeated, with substantially variable magnitude and no corresponding first-attempt advantage on the third run. [Third run](../benchmarks/genesis-009-final-ab.md) · [Replacement cells](../benchmarks/genesis-009-final-qwen-replacements.md) · [Per-task matrix](../benchmarks/genesis-009-final-matrix.md)

The third run issued 51 model requests. Literal attempts reported 5,696 input and 1,049 output tokens, with median first visible content at 272 ms. Hash-bound attempts reported 5,976 input and 628 output tokens, with median first visible content at 286.5 ms. The respective estimated inputs were 18,857 and 19,080. All completions reported `stop` and reported zero reasoning tokens. Active totals were 64.665 s and 113.979 s, including 24.492 s and 18.704 s of generation. Normal pressure was recorded at all 51 inference admissions. Sampled swap ranged from 929,824,768 to 946,601,984 bytes. This is a host observation, with no isolated peak, per-model resident memory or KV-cache measurement. The 1 GiB guest value was assigned memory. [Raw receipts](../benchmarks/genesis-009-final-ab.json)

Most failed attempts involved invalid structured output (19 literal, 15 hash-bound). Literal also had one anchor mismatch and two incorrect semantic corrections. Hash-bound had three compiler failures and two incorrect semantic corrections. A separate production diagnostic adapter pilot failed both C01 and C04 before proposing an edit. All four responses lacked the required usable single-line replacement. These two pilot cells do not enter the A/B or coding scores. [Pilot JSON](../benchmarks/genesis-009-final-adapter-pilot.json)

The development worker reopened the 28 terminal A/B cells with the identical report SHA-256 `5d2e59c4ac3c4de823c2943c3a0eb758dbdacd1335c588e51120fe3b00f83105` and the identical set of 32 distinct guest receipts. SQLite integrity and foreign-key checks passed. Application schema support remains 012 and this evaluation adds no migration or production changes. [Third run](../benchmarks/genesis-009-final-ab.md)

### Coding deployment comparison

Both configurations completed three clean observations per task across the same 16 qualified development tasks. The unit of coverage is a task. The denominators count its repeated observations. The table reports first-attempt and final verified outcomes after separate S04 adjudication.

| Configuration | First | Final | Compiler corrections | Surgical edits | Behavior | Test generation |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Qwen3.5 9B · 4-bit MLX | 14/48 | 21/48 | 10/18 | 8/24 | 3/3 | 0/3 |
| Qwen2.5-Coder 7B · Q4_K_M GGUF | 29/48 | 35/48 | 18/18 | 14/24 | 3/3 | 0/3 |

Coder's frozen result was 30/48 first and 37/48 final. Two exact S04 candidates passed the original evaluator and failed the independent null assertion. Both used the fallback only for undefined. The raw runs remain intact. The adjudication removes two final successes from Coder and one first-attempt success. Qwen3.5's recorded passes survived this check. The original correction budget was frozen before measurement. No extra correction was run for a candidate accepted by the original evaluator. Excluding S04 entirely as a sensitivity check gives 20/45 for Qwen3.5 and 35/45 for Coder. [Adjudication](../benchmarks/genesis-009-final-s04.json) · [Per-task matrix](../benchmarks/genesis-009-final-matrix.md) · [Machine-readable matrix](../benchmarks/genesis-009-final-matrix.json)

Coder made 66 requests with 18 corrections. Qwen3.5 made 82 requests with 34 corrections. Across all attempts and secondary indicators, 43 Qwen3.5 and 12 Coder attempts produced invalid structured output. Compiler failures were 11 and 14 respectively. Semantic failure counts were 9 and 8, including the two supplemental S04 reversals for Coder. Secondary labels can overlap. T01 remained 0/3 for both. Coder adopted the referenced declaration in its test proposals, while imports, syntax and substantive assertions still failed. Two incomplete Coder test sources were reported as provider `stop`; the compiler identified unterminated strings. Such cases are distinct from an observed output-budget stop. The independent T01 reference caught both mutations. [Coder reports](../benchmarks/genesis-009-final-coder-1.md) · [Second repetition](../benchmarks/genesis-009-final-coder-2.md) · [Third repetition](../benchmarks/genesis-009-final-coder-3.md) · [Performance and failure data](../benchmarks/genesis-009-final-performance.json)

The official Apache-2.0 GGUF was downloaded from the pinned repository revision `13fb94bfda8c8cf22497dc57b78f391a9acb426a` and checked at 4,683,073,536 bytes with observed SHA-256 `509287f78cb4d4cf6b3843734733b914b2c158e43e22a7f4bf5e963800894d3c`. LM Studio confirmed Q4_K_M and 8,192 loaded context tokens with a single slot. It used llama.cpp Metal 2.83.0. The baseline used MLX NAX Metal 1.15.2. Weights, tokenizers, quantization formats, runtime and run chronology prevent attribution to model intelligence alone. The evidence supports Coder as a candidate for supervised compiler fixes in this setting. It establishes no held-out or generalization gain. [Official card](https://huggingface.co/Qwen/Qwen2.5-Coder-7B-Instruct-GGUF) · [Pinned artifact](https://huggingface.co/Qwen/Qwen2.5-Coder-7B-Instruct-GGUF/blob/13fb94bfda8c8cf22497dc57b78f391a9acb426a/qwen2.5-coder-7b-instruct-q4_k_m.gguf)

All three Coder checkpoint reports survived cold worker reopen byte-for-byte, with the same total of 108 guest receipts. All observed guest operations in the Coder reports recorded cleanup. The benchmark SQLite passed integrity and foreign-key checks. LM Studio ended with neither benchmark model loaded and its saved runtime settings were not changed. The development-only evidence leaves Continuum at 0.6.2 and its application schema at 012. No Genesis holdout, deterministic routing policy, or autonomous write permissions changed.

[Performance notes](../PERFORMANCE.md) · [Technical summary for Boardy](GENESIS_009_BOARDY_SUMMARY.md)

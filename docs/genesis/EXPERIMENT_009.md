# Genesis 009 · Supervised model comparison

Status **PARTIAL**. The independent evaluator audit and third matched Qwen trial are complete. The separate Coder deployment comparison is pending. The installed SmolLM2 was evaluated separately for routing only.

The worker retained the original developmental fixtures, exact Qwen weight SHA-256, 4-bit MLX, 8,192 loaded context, single-slot dispatch, approval binding and verifier settings. Alternative configurations require their own model and backend provenance. Keep coding and routing outcomes separate and never apply experimental changes to the production checkout.

The repeat closed all 28 cells. First and final verified rates were 2/14 with literal anchors and 3/14 with hash binding. Two historical evaluator defects were reproduced and excluded from model attribution. The replacement holdout was qualified, frozen and kept separate from prompt development. [Baseline repeat](../SURGICAL_EDIT_COMPARISON.md) · [Qualification manifest](../../benchmarks/genesis-v1.1/qualification.json)

For the coding deployment comparison, pin the official Qwen2.5-Coder-7B-Instruct Q4_K_M GGUF by SHA-256, verify the loaded context and runtime, use exactly the qualified development tasks and separately frozen evaluation set, and record backend differences and resource pressure. Keep independent lab supervision and exact per-operation approvals. [Artifact and procedure](../MODEL_EVALUATION.md)

## Qualified Qwen holdout

The v1.1 standard strategy verified 2/5 at its first attempt and 2/5 after the bounded correction stage. All five evaluator controls had already passed qualification. The three failed tasks remained model outcomes with separate compiler, semantic and runtime receipts. One identical model reproposal was explicitly reviewed and independently rerun in a new workspace. Restarting the worker retained the same five terminal cells and 18 guest execution IDs. Holdout results were excluded from prompt and configuration changes. [Evidence](../benchmarks/genesis-v1.1-held-out.json)

## Final evaluation checkpoint · 2026-11-27

The owner authorized the official Qwen2.5-Coder-7B-Instruct Q4_K_M artifact. The earlier authorization blocker above records the prior checkpoint. The independent evaluator audit qualified 16 frozen development evaluators with reference and negative controls. The audit made 80 distinct guest executions, including the compiler diagnostic and supplemental controls. Both preserved passing S04 candidate hashes also passed a separately added null-case test. Original evidence and holdout definitions remain frozen. [Method](GENESIS_009_FINAL_METHOD.md) · [Audit JSON](../benchmarks/genesis-009-final-audit.json) · [S04 adjudication](../benchmarks/genesis-009-final-s04.json)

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

### Coding deployment comparison checkpoint

Qwen3.5 9B provisionally covers all 16 qualified tasks with 48 clean observations, 14/48 first-attempt verifications and 21/48 final verifications. B01 passed 3/3 and T01 passed 0/3. The Coder arm needs the verified official file before inference. The frozen study compares complete deployments, since model weights, tokenization, 4-bit representation and MLX versus llama.cpp differ. The benchmark does not estimate an architecture-only effect. [Coverage](../benchmarks/genesis-009-final-matrix.md)

The official Apache-2.0 GGUF is pinned to Hugging Face repository revision `13fb94bfda8c8cf22497dc57b78f391a9acb426a`, size 4,683,073,536 bytes, and expected SHA-256 `509287f78cb4d4cf6b3843734733b914b2c158e43e22a7f4bf5e963800894d3c`. LM Studio has a llama.cpp Metal backend available. The artifact is checked against both size and hash before loading. No additional model is needed. [Official model card](https://huggingface.co/Qwen/Qwen2.5-Coder-7B-Instruct-GGUF) · [Pinned artifact](https://huggingface.co/Qwen/Qwen2.5-Coder-7B-Instruct-GGUF/blob/13fb94bfda8c8cf22497dc57b78f391a9acb426a/qwen2.5-coder-7b-instruct-q4_k_m.gguf)

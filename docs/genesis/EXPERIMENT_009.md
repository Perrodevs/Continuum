# Genesis 009 · Supervised model comparison

Status **PARTIAL**. The existing Qwen coding baseline was repeated. The comparison with a separate coding-specialized model is **BLOCKED pending authorization**. The installed SmolLM2 model was evaluated separately on routing only.

The worker retained the original developmental fixtures, exact Qwen weight SHA-256, 4-bit MLX, 8,192 loaded context, single-slot dispatch, approval binding and verifier settings. Alternative configurations require their own model and backend provenance. Keep coding and routing outcomes separate and never apply experimental changes to the production checkout.

The repeat closed all 28 cells. First and final verified rates were 2/14 with literal anchors and 3/14 with hash binding. Two historical evaluator defects were reproduced and excluded from model attribution. The replacement holdout was qualified, frozen and kept separate from prompt development. [Baseline repeat](../SURGICAL_EDIT_COMPARISON.md) · [Qualification manifest](../../benchmarks/genesis-v1.1/qualification.json)

For a future authorized comparison, pin the official Qwen2.5-Coder-7B-Instruct Q4_K_M GGUF by SHA-256, verify the loaded context and runtime, use exactly the qualified development tasks and separately frozen evaluation set, and record backend differences and resource pressure. Keep independent lab supervision and exact per-operation approvals. [Artifact and procedure](../MODEL_EVALUATION.md)

## Qualified Qwen holdout

The v1.1 standard strategy verified 2/5 at its first attempt and 2/5 after the bounded correction stage. All five evaluator controls had already passed qualification. The three failed tasks remained model outcomes with separate compiler, semantic and runtime receipts. One identical model reproposal was explicitly reviewed and independently rerun in a new workspace. Restarting the worker retained the same five terminal cells and 18 guest execution IDs. Holdout results were excluded from prompt and configuration changes. [Evidence](../benchmarks/genesis-v1.1-held-out.json)

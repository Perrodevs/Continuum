# Genesis 010 · Controlled Model Evaluation

Status **planned**. Genesis 009 qualified 16 development evaluators and found that Coder's GGUF deployment had higher verified compiler-repair rates than Qwen3.5's MLX deployment. Both failed every T01 repetition. Boardy's follow-up requests tighter control of runtime, quantization and thinking, with performance measured separately from verified accuracy.

Use verified Qwen3.5 9B and Qwen2.5-Coder 7B GGUF Q4_K_M artifacts if available and explicitly authorized. Pin revision, size and SHA-256. Use the same llama.cpp runtime, effective context, input and output limits, supported thinking settings, correction budget, and qualified task/evaluator bytes. Record the exact chat templates and verify their compatibility before starting. Preserve independent controls, exact approvals, isolation and a pre-frozen held-out partition. Track verified accuracy, provider token usage and corrections. Record prompt latency, speed, resource allocation and wall time in a separate performance run. Architecture, tokenizer, model-specific templates and modeling capabilities remain differences even with matched hardware and format.

## Genesis 009 thinking evidence

The preserved worker configuration specifies `reasoning_effort none`. The structured LM Studio request path sets that field unconditionally. The final Qwen A/B receipts report zero reasoning tokens on all 51 requests. Qwen's selected load recorded 8,192 context and one slot. The benchmark did not record a provider-side prompt trace, an applied template snapshot, or internal budget allocation. Internal thinking enforcement and any unreported consumption of context are **UNKNOWN**. The request parameter and provider usage describe their respective layers. [Preserved evidence](EXPERIMENT_009.md)

Genesis 010 requires separate authorization to download or execute. No held-out data is used to tune the configuration.

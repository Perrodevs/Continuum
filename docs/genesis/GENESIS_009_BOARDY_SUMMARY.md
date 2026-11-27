# Genesis 009 technical summary for Boardy

The third matched Qwen3.5-9B A/B at 8,192 tokens verified 3/14 with literal anchors and 6/14 with hash-bound edits. Across three clean observations per task, final results were 8/42 and 18/42. The magnitude varied across runs, and only one hash-bound task succeeded consistently.

Independent positive and negative controls qualified the frozen checks on all 16 selected development evaluators in the offline VM. The S04 evaluator omitted explicit null coverage. Both preserved Qwen3.5 success candidates passed a supplemental null assertion. The same assertion rejected two Coder candidates, lowering Coder from 37/48 frozen to 35/48 adjudicated. The raw and adjudicated reports remain separate.

On the 16-task, three-repeat deployment comparison, Qwen3.5-9B 4-bit MLX scored 14/48 first and 21/48 final. Qwen2.5-Coder-7B Q4_K_M GGUF scored 29/48 first and 35/48 final. Coder verified 18/18 compiler corrections versus 10/18. Both scored 0/3 on test generation. Different runtime, tokenization, quantization and run chronology limit causal attribution. No held-out data was used for tuning or rescoring.

Checkpoint reopening preserved the terminal outcomes and execution receipts without replay. Deterministic routing stays enabled and autonomous multi-agent writes remain disabled. [Full report](EXPERIMENT_009.md) · [Per-task matrix](../benchmarks/genesis-009-final-matrix.md)

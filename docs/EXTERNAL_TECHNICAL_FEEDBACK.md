# External technical feedback

Boardy recommended testing surgical edits before enabling multi-agent modifications, separating anchor errors from semantic errors, comparing models on identical tasks, measuring first and eventual verified outcomes, retaining held-out tasks, using canonical shared role context and basing future model routing on difficulty and capabilities. These suggestions came from the project owner’s supplied summary.

Genesis 004 and 008 independently document static verification failures and anchor matching failures. Genesis Benchmark compares the two anchor mechanisms using the same production precision renderer and offline evaluator. The scope is a supervisor-operated lab. Automatic multi-agent modification and model switching remain disabled.

A downstream summary can be shared without source or fixture contents. The measured execution summary is kept with [the comparison](SURGICAL_EDIT_COMPARISON.md).

## Adaptive Model Intelligence follow-up

The LFM upstream cards confirm published small MLX and GGUF variants. Their published tests do not establish tool-routing accuracy. The Rooster card reports degraded HumanEval+ relative to its base. LoNE uses Core ML and ANE-specific graph and numeric adaptations. Continuum did not adopt it. Current routing and coding profiles keep local results separate from those upstream claims. [Technical model review](MODEL_EVALUATION.md)

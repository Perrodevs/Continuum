# Model registry and routing

Goal Mode's registry queries only the existing local LM Studio and Ollama endpoints. LM Studio supplies installed language models, their advertised limits, tool capability hints and running instance IDs when available. Ollama combines its installed catalog with the running model list. The registry distinguishes disk size from reported resident allocation and shows unavailable fields explicitly. Observed contract counts and last durations come from up to 64 persisted successful role attempts.

A goal is pinned to a default configuration. Choose a model manually, reuse the selected local Models entry, or start with the sole loaded model. Each role can override the default and can be allowed to fall back to it when the preferred runtime is unavailable. Routing resolves the actual loaded identifier and clamps the active context to the user's request and provider limits. When resident context is unreported, the route caps it at 8,192 tokens and marks the capacity as unverified by the provider.

The role determines the capability requirement for planning, coding advice, test planning or review. Each request sends the structured response schema and independently validates the resulting handoff. The registry reports actual accepted contracts separately from advertised native tool support. Native tool routes remain unavailable in Goal Mode. The existing Chat and Agent provider choices are preserved. Natural-language dispatch across every task category, performance-based ranking across multiple models, and general provider-managed loading remain future work.

## Capability admission and independent evaluation

The role routes now record tier, minimum context, independent verification needs and observed contract summaries. Tier 3 uses a 2,048-token minimum. Existing explicit model configurations remain authoritative. A loaded model with insufficient context can only fall back to a configuration selected in advance. Resource warnings stop dispatch through the same shared queue and remain observable.

The Intelligence Inspector also previews deterministic intent classification without executing the classified action. The frozen routing-v1 input and labels cover precise verification, source retrieval, tool selection, planning, code and diagnostics, independent review and ambiguous requests. Compare a lightweight candidate on that exact profile. Constrained structure, classified intent and permission to invoke tools are separate signals.

The rules baseline correctly classified 20/20 designed fixtures. The installed SmolLM2 135M Ollama candidate produced 20/20 structurally valid responses and classified 4/20 correctly. Rules remain the default for the covered workflow. More independently authored, multilingual inputs are needed before inferring general routing accuracy. [Routing evidence](benchmarks/routing-v1-smollm2.json)

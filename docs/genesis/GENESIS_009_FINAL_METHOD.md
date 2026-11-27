# Genesis 009 final evaluation method

The matched panel is the original 14 tasks. The coding comparison adds the first lexicographic ID in each of the two other categories, B01 (behavior) and T01 (test generation). This 16-task rule was sealed before further model inference. Both configurations use the same task bytes, one permitted correction, identical output schemas and acceptance procedures, LM Studio with 8,192 effective tokens, and copied workspaces. For both configurations the model sees the same task, visible inputs and, when applicable, a recorded diagnostic. The audit controls and evaluator source stay out of requests.

## Independent controls and adjudication

The signed Alpine guest checked both a known-correct and an independently incorrect candidate for every selected evaluator. Compiler preflight reproduced exact codes and source locations. Semantic negatives failed independent behavior assertions. T01's inadequate suite passed its base execution and survived one mutation, and its reference suite detected both mutations. The audit retains sealed fixture, control and execution hashes. No source from the live Continuum workspace is used for verification.

S04's frozen tests permitted an incorrect undefined-only fallback because they lacked an explicit null case. A supplemental test in a copied evaluator accepted the reference and rejected that probe. The passing proposals from the original trial and third trial were reconstructed from their recorded diffs and matched their recorded SHA-256 values. Both passed the supplemental test. Keep its original verification evidence, the frozen suite and this adjudication separate. No qualification claim extends to v1 tasks outside the 16-task study.

The per-task matrix preserves raw rows. A row with resource rejection, timeout, provider failure, unavailable verification or permission denial is not counted as a clean model observation. This includes the previous S02 hash-bound work interrupted by memory pressure and the previous C03 hash-bound attempt stopped before inference. Comparability means the same frozen evaluator and edit mechanism. The supplemental S04 check is repeated for every exact candidate that was recorded as verified. The raw reports retain their frozen verdicts. The separate adjudication changes a final comparison outcome only when the supplemental check fails. A post-run correction is outside the original capped trial.

## Execution and recovery

The third matched trial starts with the opposite mechanism order from the first two and alternates by task. It preserves the historical literal and hash-bound prompt and rendering logic. It reuses independently reproduced compiler text, with the exact fixture and receipt recorded. Historical active time includes fresh diagnostic guest starts. Final active time reuses those diagnostics and separates inference and offline verification. Compare timings with that difference stated. A small production diagnostic adapter pilot runs separately on C01 and C04 and does not enter matched scores.

The developer test worker records first nonblank visible content separately from provider token counts. It persists generated changes for digest review, then can verify approved hashes without an inference model loaded. Host pressure is sampled before dispatch and each guest operation. Completed cells reopen without replay. Commands use the standard offline guest, exact per-operation approvals and independent assertions. A mismatch of model, suite, order or audit seal blocks resumption under the old run ID.

Reproduce qualification with `CONTINUUM_FINAL_AUDIT_OUTPUT`, the existing `CONTINUUM_RUNTIME_DATA` and the ignored `offline_genesis_final_audit` test. Pass that report as `CONTINUUM_BENCH_FINAL_AUDIT` to the benchmark worker. Set `CONTINUUM_BENCH_VARIANTS=qualified` for hash-bound editing on matched tasks and full-file standard generation on B01/T01. Set `CONTINUUM_BENCH_VERIFY_ONLY=1` with the exact reviewed proposal digests to check pending candidates offline. Use the original paired variants for A/B.

The two distributions differ in model weights, tokenizer, architecture, quantization and MLX versus llama.cpp runtime. This design compares deployment configurations. It cannot isolate the causal contribution of any one of those differences.

Rebuild the per-task reports from the repository root with:

```sh
python3 tools/genesis/final-matrix.py docs/benchmarks/genesis-009-final-manifest.json docs/benchmarks/genesis-009-final-matrix
```

The manifest pins the task and weight hashes. Its planned comparison entries are listed separately if no corresponding report exists. The balanced table uses only task repetitions present for both configurations. The observed table retains coverage and outcome counts for each configuration independently.

In the coding deployment comparison, the Qwen3.5 series reuses qualified historical hash-bound observations and its final development repeats. The Coder series runs later, in three task orders across the same panel. Date, request order and earlier diagnostic guest startups are additional sources of variation. Load time, provider-reported tokens and effective token throughput are reported separately from VM verification duration. Warm reloads and initial loads are labeled separately where observed.

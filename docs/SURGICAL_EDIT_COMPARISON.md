# Matched surgical-edit comparison · Genesis Benchmark v1

Fourteen matched development tasks covered eight localized code edits and six actual TypeScript diagnostic corrections. Every task ran with both mechanisms. Qwen3.5 9B was the same installed 4-bit MLX checkpoint in LM Studio, effective context 8,192, one request at a time and a nominal 1,024-token output cap. Each arm and task had one optional retry. The test worker used the production precision renderer, exact Agent file approvals and approved offline guest snapshots. No candidate was integrated into Continuum.

| Metric | A · literal model anchor | B · diagnostic hash-bound location |
| --- | --- | --- |
| First-attempt verified | 2/14 (14.3%) | 5/14 (35.7%) |
| Final verified | 3/14 (21.4%) | 9/14 (64.3%) |
| Anchor failures / model-anchor attempts | 2/26 (7.7%) | No model-anchor attempts |
| Tasks affected by anchor failure | 2/14 | 0/14 |
| Observed semantic failures / runtime-evaluated attempts | 1/4 | 1/10 |
| Requests / correction requests | 26 / 12 | 23 / 9 |
| Estimated input / provider input / provider output | 19,549 / 5,899 / 1,038 | 16,192 / 5,021 / 945 |
| Active wall time | 104.051 s | 128.570 s |

C01 reproduced TS2345 from the original fixture. A's reviewed change passed strict TypeScript, then failed an independent assertion about the actual label. B's reviewed change passed both strict TypeScript and the offline test. B reached verified completion on five of six compiler tasks. A reached verified completion on one. Both mechanisms still produced malformed or out-of-scope replacement shapes, including on C05, S05, S06 and S07. An anchor match by itself confers no correctness.

The experiment paused under macOS memory pressure and resumed from the same SQLite checkpoint after releasing the model and checking pressure. One B verification on S02 stopped after the accepted edit reached the guest, which counts as a resource rejection. Its later separately reviewed proposal passed verification. Active time includes actual guest checks and excludes review and pause time. The higher B total includes more valid candidates reaching guest verification.

The old mechanism is reproduced inside the current shared pipeline. Models saw different response schemas and minimal arm-specific instructions. The underlying sampled outputs were not seeded. This single sweep is preliminary evidence about these fixtures. It supports using hash-bound localization for continued supervised validation, with no general reliability or autonomous coding claim. A coding-specialized model and repeated matched runs remain appropriate after authorization.

## Other development tasks

The separately reported standard strategy verified 8 of 11 development tasks, with 6 first-attempt successes. The six behavioral fixtures all reached verification, with two requiring correction. B02's passing assertions cover false and zero. They do not establish explicit null override semantics. In test generation, T02 and T03 verified six and two TAP tests respectively and each detected both fixed mutations. T01's terminal-label contribution missed both compiler and behavioral requirements. T04's last candidate declared no runnable TAP tests. T05 initially ran nine passing tests but failed strict TypeScript. The second candidate was rejected by the existing unsafe-typing guard before any write. Secondary labels retain these combined failures separately from the headline primary-semantic count.

The smoke pilot required the guest to reproduce TS2345 and established that hash binding could produce a reviewable candidate. Its candidate reintroduced the surrounding declaration and was kept out of the scored panel. A shared single-line instruction was clarified before both arms were frozen. [Development data](benchmarks/genesis-v1-development.json) · [Development tables](benchmarks/genesis-v1-development.md)

## Held-out evaluation and adjudication

All five held-out fixtures were attempted after freezing the completed 25-task development report at `46f928df91d637494abcd8cabe455de37e406f05fe35b12e2cca0e42aa5d9a46`. The standard strategy was selected for the independent panel. It supports tasks with and without a designated edit line. This panel does not measure A/B generalization. Evaluator code and assertions stayed outside the model prompt. A retry could receive a generic failure verdict and the same visible source.

The raw end-to-end result was **0/5** on both first and final attempts. Three tasks produced valid independent model outcomes (H01, H02, H04). All three fell short. H03 reproduced a real TS2551 while the fixture gate was frozen to TS2339, so no model request occurred. H05 ran twice, but a non-executing syntax audit confirmed that its immutable Python evaluator contains an unterminated string. Its raw runtime failure is an evaluator error for scoring purposes, not an attributable model result. Preserve both fixtures and the original records. A corrected independent partition needs a separate suite version.

Held-out requested 8 model responses and recorded 4,872 estimated input, 1,460 reported input and 660 reported output tokens in 73.604 active seconds. [Held-out data](benchmarks/genesis-v1-held-out.json) · [Held-out tables](benchmarks/genesis-v1-held-out.md) · [Evaluator adjudication](benchmarks/genesis-v1-adjudication.json)

## Recovery

After the final benchmark worker closed, each partition was opened again with the same configuration. Both the full serialized checkpoint and every receipt ID matched, with 39 development cells and 81 execution IDs, and five reserved cells and 18 execution IDs. No resume action dispatched a model or guest command. SQLite integrity returned `ok` and the foreign-key check returned zero rows.

## 0.6.2 matched repeat

The previously compiled 0.6.1 worker ran all 14 identical development pairs again on the same weight fingerprint, MLX backend, 8,192 loaded context, nominal 1,024-token output budget, original prompts, unseeded provider defaults, and single retry. C01 began anchored and pair order alternated. The original candidate bytes were never reused as a solution. Fresh workspaces, exact reviewed hashes and the original approved offline commands were used for every verification. The run paused once under OS memory pressure and continued after model unload, VM-only qualification and reload. Scheduling and provider cache state can differ between passes.

| Measure | Literal anchors | Hash-bound |
| --- | ---: | ---: |
| First-attempt verified | 2/14 | 3/14 |
| Final verified | 2/14 | 3/14 |
| Anchor failures | 0/26 literal attempts | No literal attempts |
| Tasks with an anchor failure | 0/14 | 0/14 |
| Runtime-evaluated semantic failures | 1/3 | 3/7 |
| Model requests / corrections | 26 / 12 | 24 / 10 |
| Estimated input | 19,244 | 18,098 |
| Provider input / output | 5,781 / 1,177 | 5,331 / 543 |
| Active time | 99.620 s | 108.593 s |

Hash binding again removed the literal anchor field and verified more cases, with a one-task margin. The previous 9/14 verified result did not reproduce. The repeat observed no literal matching or stale-hash failures. Rejected replacement shapes and semantic errors remained. Reopening returned the identical complete panel. This repeat evaluates the previous hash-bound mechanism. The 0.6.2 syntax-aware range adapter is covered independently by regression tests. [Repeat receipts](benchmarks/genesis-v1-repeat-062.json) · [Repeat tables](benchmarks/genesis-v1-repeat-062.md)

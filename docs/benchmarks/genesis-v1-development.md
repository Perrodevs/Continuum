# Genesis Benchmark · genesis-061-development

Suite genesis-v1 · checkpoint SHA-256 `46f928df91d637494abcd8cabe455de37e406f05fe35b12e2cca0e42aa5d9a46`.

## Recorded configuration

- context = 8192
- hardware = aarch64
- held out freeze = None
- model = continuum-genesis-061
- model revision = qwen/qwen3.5-9b@4bit
- partition = development
- provider = LM Studio
- runner revision = 7f9a04da7bd9d73f842343572f5d9322f2188dd02b045a05acd60f5d63c415e1
- runtime = Alpine 3.24.4 ARM64
- sampling = LM Studio defaults, reasoning_effort none, JSON schema constrained
- suite hash = 9a0a04dab581dd11d201e2d7c5ca53693ba3842fca39f7e4441a9463b879d530
- weights sha256 = 55d5f4090cfd4e1956669a25f8497feadc0370b523fd41996b035c1fecca478e

## Aggregate evidence

| Variant | First attempt | Final verified | Anchor failures / anchor-dependent attempts | Tasks with anchor failure | Semantic failures / runtime-evaluated fixes | Requests | Estimated input | Reported input / output | Active seconds |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| anchored | 2/14 (14.3%) | 3/14 (21.4%) | 2/26 (7.7%) | 2/14 (14.3%) | 1/4 (25.0%) | 26 | 19549 | 5899 / 1038 | 104.051 |
| hash_bound | 5/14 (35.7%) | 9/14 (64.3%) | unavailable | 0/14 (0.0%) | 1/10 (10.0%) | 23 | 16192 | 5021 / 945 | 128.570 |
| standard | 6/11 (54.5%) | 8/11 (72.7%) | unavailable | 0/11 (0.0%) | 1/15 (6.7%) | 16 | 11464 | 3574 / 3117 | 177.425 |

## Task outcomes

| Task | Variant | Status | Attempts to green | Requests | Latest failure | Mandatory static / runtime | Mutation verdicts |
| --- | --- | --- | --- | --- | --- | --- | --- |
| B01 | standard | verified | 1 | 1 | — | 0 / 0 | — |
| B02 | standard | verified | 1 | 1 | — | 0 / 0 | — |
| B03 | standard | verified | 1 | 1 | — | 0 / 0 | — |
| B04 | standard | verified | 1 | 1 | — | 0 / 0 | — |
| B05 | standard | verified | 2 | 2 | — | 0 / 0 | — |
| B06 | standard | verified | 2 | 2 | — | 0 / 0 | — |
| C01 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C01 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| C02 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C02 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| C03 | anchored | verified | 1 | 1 | — | 0 / 0 | — |
| C03 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| C04 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C04 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| C05 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C05 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C06 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C06 | hash_bound | verified | 2 | 2 | — | 0 / 0 | — |
| S01 | anchored | failed | unavailable | 2 | anchor_mismatch | unavailable / unavailable | — |
| S01 | hash_bound | verified | 2 | 2 | — | 0 / 0 | — |
| S02 | anchored | verified | 2 | 2 | — | 0 / 0 | — |
| S02 | hash_bound | verified | 2 | 2 | — | 0 / 0 | — |
| S03 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S03 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| S04 | anchored | verified | 1 | 1 | — | 0 / 0 | — |
| S04 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S05 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S05 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S06 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S06 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S07 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S07 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S08 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S08 | hash_bound | verified | 2 | 2 | — | 0 / 0 | — |
| T01 | standard | failed | unavailable | 2 | compiler_failure | 2 / 1 | — |
| T02 | standard | verified | 1 | 1 | — | 0 / 0 | rounding detected, clamping detected |
| T03 | standard | verified | 1 | 1 | — | 0 / 0 | blank detected, fallback detected |
| T04 | standard | failed | unavailable | 2 | incomplete_requirement_coverage | 0 / 0 | — |
| T05 | standard | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |

Rates use terminal, evaluated cells. Timing excludes pauses and review time.
Provider token sums use available receipts only. See JSON for coverage and individual observations.
No held-out score is implied by a development report.

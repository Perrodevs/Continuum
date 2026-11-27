# Genesis Benchmark · genesis-062-repeat

Suite genesis-v1 · checkpoint SHA-256 `cd54631827f8cc9a6c47ba8734a69fb503c50c1aac56efad7fad9b35f9b0feb9`.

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
| anchored | 2/14 (14.3%) | 2/14 (14.3%) | 0/26 (0.0%) | 0/14 (0.0%) | 1/3 (33.3%) | 26 | 19244 | 5781 / 1177 | 99.620 |
| hash_bound | 3/14 (21.4%) | 3/14 (21.4%) | unavailable | 0/14 (0.0%) | 3/7 (42.9%) | 24 | 18098 | 5331 / 543 | 108.593 |

## Task outcomes

| Task | Variant | Status | Attempts to green | Requests | Latest failure | Mandatory static / runtime | Mutation verdicts |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C01 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C01 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C02 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C02 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| C03 | anchored | verified | 1 | 1 | — | 0 / 0 | — |
| C03 | hash_bound | failed | unavailable | 1 | invalid_structured_output | unavailable / unavailable | — |
| C04 | anchored | verified | 1 | 1 | — | 0 / 0 | — |
| C04 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C05 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C05 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C06 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C06 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| S01 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S01 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| S02 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S02 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S03 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S03 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S04 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S04 | hash_bound | failed | unavailable | 2 | incorrect_semantic_fix | 0 / 1 | — |
| S05 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S05 | hash_bound | failed | unavailable | 2 | incorrect_semantic_fix | 0 / 1 | — |
| S06 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S06 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S07 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S07 | hash_bound | failed | unavailable | 2 | incorrect_semantic_fix | 0 / 1 | — |
| S08 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S08 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |

Rates use terminal, evaluated cells. Timing excludes pauses and review time.
Provider token sums use available receipts only. See JSON for coverage and individual observations.
No held-out score is implied by a development report.

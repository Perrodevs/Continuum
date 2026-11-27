# Genesis Benchmark · qwen-ab-final

Suite genesis-v1 · checkpoint SHA-256 `5d2e59c4ac3c4de823c2943c3a0eb758dbdacd1335c588e51120fe3b00f83105`.

## Recorded configuration

- context = 8192
- development audit sha256 = 91a8af2bddc2d172ee6b03768393d261cf074918f5645dca39981ac0cc322f22
- hardware = aarch64
- held out freeze = None
- model = continuum-genesis-061
- model revision = qwen/qwen3.5-9b@4bit
- partition = development
- planned order = C01,C02,C03,C04,C05,C06,S01,S02,S03,S04,S05,S06,S07,S08
- planned variants = hash_bound,anchored
- provider = LM Studio
- qualification sha256 = None
- runner revision = bf9d29b1e2577f0b3b2f1dd0926f25c9e217fc35af5232e98a8a41dbe5ce28da
- runtime = Alpine 3.24.4 ARM64
- sampling = LM Studio defaults, reasoning_effort none, JSON schema constrained
- suite = genesis-v1
- suite hash = 9a0a04dab581dd11d201e2d7c5ca53693ba3842fca39f7e4441a9463b879d530
- weights sha256 = 55d5f4090cfd4e1956669a25f8497feadc0370b523fd41996b035c1fecca478e

## Aggregate evidence

| Variant | First attempt | Final verified | Anchor failures / anchor-dependent attempts | Tasks with anchor failure | Semantic failures / runtime-evaluated fixes | Requests | Estimated input | Reported input / output | Active seconds |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| anchored | 3/14 (21.4%) | 3/14 (21.4%) | 1/25 (4.0%) | 1/14 (7.1%) | 2/5 (40.0%) | 25 | 18857 | 5696 / 1049 | 64.665 |
| hash_bound | 2/14 (14.3%) | 6/14 (42.9%) | unavailable | 0/14 (0.0%) | 2/11 (18.2%) | 26 | 19080 | 5976 / 628 | 113.979 |

## Task outcomes

| Task | Variant | Status | Attempts to green | Requests | Latest failure | Mandatory static / runtime | Mutation verdicts |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C01 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C01 | hash_bound | verified | 2 | 2 | — | 0 / 0 | — |
| C02 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C02 | hash_bound | failed | unavailable | 2 | compiler_failure | 2 / 1 | — |
| C03 | anchored | verified | 1 | 1 | — | 0 / 0 | — |
| C03 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C04 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C04 | hash_bound | verified | 2 | 2 | — | 0 / 0 | — |
| C05 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| C05 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| C06 | anchored | failed | unavailable | 2 | incorrect_semantic_fix | 0 / 1 | — |
| C06 | hash_bound | failed | unavailable | 2 | incorrect_semantic_fix | 0 / 1 | — |
| S01 | anchored | verified | 1 | 1 | — | 0 / 0 | — |
| S01 | hash_bound | verified | 2 | 2 | — | 0 / 0 | — |
| S02 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S02 | hash_bound | failed | unavailable | 2 | incorrect_semantic_fix | 0 / 1 | — |
| S03 | anchored | verified | 1 | 1 | — | 0 / 0 | — |
| S03 | hash_bound | verified | 2 | 2 | — | 0 / 0 | — |
| S04 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S04 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| S05 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S05 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S06 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S06 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S07 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S07 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S08 | anchored | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |
| S08 | hash_bound | failed | unavailable | 2 | invalid_structured_output | unavailable / unavailable | — |

Rates use terminal, evaluated cells. Timing excludes pauses and review time.
Provider token sums use available receipts only. See JSON for coverage and individual observations.
No held-out score is implied by a development report.

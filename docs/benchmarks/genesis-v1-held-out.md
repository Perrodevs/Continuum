# Genesis Benchmark · genesis-061-held-out

Suite genesis-v1 · checkpoint SHA-256 `c8a5198754eb6b1ae672ac620b172a985180f39ad4d1a54e43e39b56d59b5438`.

## Recorded configuration

- context = 8192
- hardware = aarch64
- held out freeze = 46f928df91d637494abcd8cabe455de37e406f05fe35b12e2cca0e42aa5d9a46
- model = continuum-genesis-061
- model revision = qwen/qwen3.5-9b@4bit
- partition = held_out
- provider = LM Studio
- runner revision = 7f9a04da7bd9d73f842343572f5d9322f2188dd02b045a05acd60f5d63c415e1
- runtime = Alpine 3.24.4 ARM64
- sampling = LM Studio defaults, reasoning_effort none, JSON schema constrained
- suite hash = 9a0a04dab581dd11d201e2d7c5ca53693ba3842fca39f7e4441a9463b879d530
- weights sha256 = 55d5f4090cfd4e1956669a25f8497feadc0370b523fd41996b035c1fecca478e

## Aggregate evidence

| Variant | First attempt | Final verified | Anchor failures / anchor-dependent attempts | Tasks with anchor failure | Semantic failures / runtime-evaluated fixes | Requests | Estimated input | Reported input / output | Active seconds |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| standard | 0/5 (0.0%) | 0/5 (0.0%) | unavailable | 0/5 (0.0%) | 4/8 (50.0%) | 8 | 4872 | 1460 / 660 | 73.604 |

## Task outcomes

| Task | Variant | Status | Attempts to green | Requests | Latest failure | Mandatory static / runtime | Mutation verdicts |
| --- | --- | --- | --- | --- | --- | --- | --- |
| H01 | standard | failed | unavailable | 2 | incorrect_semantic_fix | 0 / 1 | — |
| H02 | standard | failed | unavailable | 2 | incorrect_semantic_fix | 0 / 1 | — |
| H03 | standard | failed | unavailable | 0 | verification_unavailable | unavailable / unavailable | — |
| H04 | standard | failed | unavailable | 2 | runtime_failure | 0 / 1 | — |
| H05 | standard | failed | unavailable | 2 | runtime_failure | 0 / 1 | — |

Rates use terminal, evaluated cells. Timing excludes pauses and review time.
Provider token sums use available receipts only. See JSON for coverage and individual observations.
No held-out score is implied by a development report.

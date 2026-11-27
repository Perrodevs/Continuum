# Genesis Benchmark · genesis-062-held-out

Suite genesis-v1.1 · checkpoint SHA-256 `36030dc029a696b48d8009a76d91a84647362c1755e524a0e0499d1d0a675b6a`.

## Recorded configuration

- context = 8192
- hardware = aarch64
- held out freeze = 46f928df91d637494abcd8cabe455de37e406f05fe35b12e2cca0e42aa5d9a46
- model = continuum-genesis-061
- model revision = qwen/qwen3.5-9b@4bit
- partition = held_out
- provider = LM Studio
- qualification sha256 = 54905d7a4cee00b17107295240f8884e64931d06418dccfe79e2ebb76342cf70
- runner revision = 8e9e8cf85f2856dd887bea0b42bd68a1ca3f0bc9ace191a358618825e1245e3a
- runtime = Alpine 3.24.4 ARM64
- sampling = LM Studio defaults, reasoning_effort none, JSON schema constrained
- suite = genesis-v1.1
- suite hash = 0df00b446bddb8277091341e196cd3c7807253819d5273339975a9dfbb0d9b83
- weights sha256 = 55d5f4090cfd4e1956669a25f8497feadc0370b523fd41996b035c1fecca478e

## Aggregate evidence

| Variant | First attempt | Final verified | Anchor failures / anchor-dependent attempts | Tasks with anchor failure | Semantic failures / runtime-evaluated fixes | Requests | Estimated input | Reported input / output | Active seconds |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| standard | 2/5 (40.0%) | 2/5 (40.0%) | unavailable | 0/5 (0.0%) | 3/8 (37.5%) | 8 | 5633 | 1707 / 309 | 69.526 |

## Task outcomes

| Task | Variant | Status | Attempts to green | Requests | Latest failure | Mandatory static / runtime | Mutation verdicts |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K01 | standard | verified | 1 | 1 | — | 0 / 0 | — |
| K02 | standard | verified | 1 | 1 | — | 0 / 0 | — |
| K03 | standard | failed | unavailable | 2 | compiler_failure | 2 / 1 | — |
| K04 | standard | failed | unavailable | 2 | incorrect_semantic_fix | 0 / 1 | — |
| K05 | standard | failed | unavailable | 2 | incorrect_semantic_fix | 0 / 1 | — |

Rates use terminal, evaluated cells. Timing excludes pauses and review time.
Provider token sums use available receipts only. See JSON for coverage and individual observations.
No held-out score is implied by a development report.

# Genesis Benchmark · qwen-extra-2

Suite genesis-v1 · checkpoint SHA-256 `0945f122ce3a1cbcb588689036d78d6bc6f565f194d87cddcffb7e1adea1cdcc`.

## Recorded configuration

- context = 8192
- development audit sha256 = 91a8af2bddc2d172ee6b03768393d261cf074918f5645dca39981ac0cc322f22
- hardware = aarch64
- held out freeze = None
- model = continuum-genesis-061
- model revision = qwen/qwen3.5-9b@4bit
- partition = development
- planned order = T01,B01
- planned variants = qualified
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
| standard | 1/2 (50.0%) | 1/2 (50.0%) | unavailable | 0/2 (0.0%) | 1/3 (33.3%) | 3 | 2621 | 808 / 614 | 36.488 |

## Task outcomes

| Task | Variant | Status | Attempts to green | Requests | Latest failure | Mandatory static / runtime | Mutation verdicts |
| --- | --- | --- | --- | --- | --- | --- | --- |
| B01 | standard | verified | 1 | 1 | — | 0 / 0 | — |
| T01 | standard | failed | unavailable | 2 | compiler_failure | 2 / 1 | — |

Rates use terminal, evaluated cells. Timing excludes pauses and review time.
Provider token sums use available receipts only. See JSON for coverage and individual observations.
No held-out score is implied by a development report.

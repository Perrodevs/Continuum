# Genesis Benchmark · qwen-ah-replacement

Suite genesis-v1 · checkpoint SHA-256 `baf3d67744c0d9865af755efd592a231de4e29d97259de0cec2ec1f63a003ac4`.

## Recorded configuration

- context = 8192
- development audit sha256 = 91a8af2bddc2d172ee6b03768393d261cf074918f5645dca39981ac0cc322f22
- hardware = aarch64
- held out freeze = None
- model = continuum-genesis-061
- model revision = qwen/qwen3.5-9b@4bit
- partition = development
- planned order = C03,S02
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
| hash_bound | 1/2 (50.0%) | 1/2 (50.0%) | unavailable | 0/2 (0.0%) | 0/3 (0.0%) | 3 | 2442 | 804 / 52 | 31.563 |

## Task outcomes

| Task | Variant | Status | Attempts to green | Requests | Latest failure | Mandatory static / runtime | Mutation verdicts |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C03 | hash_bound | failed | unavailable | 2 | compiler_failure | 2 / 1 | — |
| S02 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |

Rates use terminal, evaluated cells. Timing excludes pauses and review time.
Provider token sums use available receipts only. See JSON for coverage and individual observations.
No held-out score is implied by a development report.

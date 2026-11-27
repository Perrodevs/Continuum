# Genesis Benchmark · coder-qualified-2

Suite genesis-v1 · checkpoint SHA-256 `673ff2d1d4b4efe9eeead47197a0fa4986cc57b60c2f1485b45350314fe6d514`.

## Recorded configuration

- context = 8192
- development audit sha256 = 91a8af2bddc2d172ee6b03768393d261cf074918f5645dca39981ac0cc322f22
- hardware = aarch64
- held out freeze = None
- model = genesis-009-coder
- model revision = Qwen/Qwen2.5-Coder-7B-Instruct-GGUF@13fb94bfda8c8cf22497dc57b78f391a9acb426a:Q4_K_M
- partition = development
- planned order = T01,B01,S08,S07,S06,S05,S04,S03,S02,S01,C06,C05,C04,C03,C02,C01
- planned variants = qualified
- provider = LM Studio
- qualification sha256 = None
- runner revision = bf9d29b1e2577f0b3b2f1dd0926f25c9e217fc35af5232e98a8a41dbe5ce28da
- runtime = Alpine 3.24.4 ARM64
- sampling = LM Studio defaults, reasoning_effort none, JSON schema constrained
- suite = genesis-v1
- suite hash = 9a0a04dab581dd11d201e2d7c5ca53693ba3842fca39f7e4441a9463b879d530
- weights sha256 = 509287f78cb4d4cf6b3843734733b914b2c158e43e22a7f4bf5e963800894d3c

## Aggregate evidence

| Variant | First attempt | Final verified | Anchor failures / anchor-dependent attempts | Tasks with anchor failure | Semantic failures / runtime-evaluated fixes | Requests | Estimated input | Reported input / output | Active seconds |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| hash_bound | 11/14 (78.6%) | 13/14 (92.9%) | unavailable | 0/14 (0.0%) | 1/15 (6.7%) | 17 | 11903 | 3634 / 427 | 114.381 |
| standard | 1/2 (50.0%) | 1/2 (50.0%) | unavailable | 0/2 (0.0%) | 0/3 (0.0%) | 3 | 2683 | 832 / 705 | 35.752 |

## Task outcomes

| Task | Variant | Status | Attempts to green | Requests | Latest failure | Mandatory static / runtime | Mutation verdicts |
| --- | --- | --- | --- | --- | --- | --- | --- |
| B01 | standard | verified | 1 | 1 | — | 0 / 0 | — |
| C01 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| C02 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| C03 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| C04 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| C05 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| C06 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| S01 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| S02 | hash_bound | verified | 2 | 2 | — | 0 / 0 | — |
| S03 | hash_bound | verified | 2 | 2 | — | 0 / 0 | — |
| S04 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| S05 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| S06 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| S07 | hash_bound | failed | unavailable | 2 | incorrect_semantic_fix | 0 / 1 | — |
| S08 | hash_bound | verified | 1 | 1 | — | 0 / 0 | — |
| T01 | standard | failed | unavailable | 2 | compiler_failure | 2 / 1 | — |

Rates use terminal, evaluated cells. Timing excludes pauses and review time.
Provider token sums use available receipts only. See JSON for coverage and individual observations.
No held-out score is implied by a development report.

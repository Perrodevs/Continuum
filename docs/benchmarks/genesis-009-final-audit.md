# Genesis 009 · Independent evaluator audit

Executed in the signed offline Alpine ARM64 VM. The 16 known-correct controls passed.
All 16 negative controls failed at the intended independent verification step.

| Task | Reproduced compiler error | Reference tests executed | Negative control |
| --- | --- | ---: | --- |
| C01 | subject.mts(6,16) | 1 | Independent runtime assertion failed. |
| C02 | subject.mts(5,19) | 1 | Independent runtime assertion failed. |
| C03 | subject.mts(5,20) | 1 | Independent runtime assertion failed. |
| C04 | subject.mts(3,18) | 2 | Independent runtime assertion failed. |
| C05 | subject.mts(2,3) | 3 | Independent runtime assertion failed. |
| C06 | subject.mts(2,3) | 2 | Independent runtime assertion failed. |
| S01 | — | 3 | Independent runtime assertion failed. |
| S02 | — | 3 | Independent runtime assertion failed. |
| S03 | — | 2 | Independent runtime assertion failed. |
| S04 | — | 3 | Independent runtime assertion failed. |
| S05 | — | 3 | Independent runtime assertion failed. |
| S06 | — | 3 | Independent runtime assertion failed. |
| S07 | — | 3 | Independent runtime assertion failed. |
| S08 | — | 3 | Independent runtime assertion failed. |
| B01 | — | 2 | Independent runtime assertion failed. |
| T01 | — | 2 | Baseline tests passed, but the ordering mutation survived. |

T01’s reference tests also caught the fallback and ordering mutations. The original S04 fixture let an undefined-only probe pass. The added null check in a separate evaluator rejected the probe and accepted the reference and both exact preserved passing candidates.

[Detailed receipts](genesis-009-final-audit.json) · [S04 supplemental adjudication](genesis-009-final-s04.json)

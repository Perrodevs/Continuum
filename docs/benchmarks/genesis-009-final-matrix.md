# Genesis 009 · per-task variability

The 14 original matched tasks, plus B01 and T01 in the coding configuration comparison.

Only terminal comparable cells enter the rates. The JSON preserves attempted and excluded runs.
Each task remains one task across repeated observations.
Final counts incorporate the separate null-case adjudication for every frozen S04 success.

| Study | Task | Configuration | Mechanism | First / valid | Final / valid | Failed | Targeting | Semantic | Corrections | Input / output | Active s | Variability |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| a/b | C01 | Qwen3.5 9B | anchored | 0/3 | 0/3 | 3 | 0 | 1 | 3 | 1949 / 208 | 34.92 | consistent failure |
| a/b | C01 | Qwen3.5 9B | hash_bound | 1/3 | 2/3 | 1 | 0 | 0 | 2 | 1629 / 102 | 35.05 | intermittent |
| a/b | C02 | Qwen3.5 9B | anchored | 0/3 | 0/3 | 3 | 0 | 0 | 3 | 1851 / 196 | 23.54 | consistent failure |
| a/b | C02 | Qwen3.5 9B | hash_bound | 2/3 | 2/3 | 1 | 0 | 0 | 1 | 1235 / 72 | 36.16 | intermittent |
| a/b | C03 | Qwen3.5 9B | anchored | 3/3 | 3/3 | 0 | 0 | 0 | 0 | 906 / 66 | 37.64 | consistent success |
| a/b | C03 | Qwen3.5 9B | hash_bound | 1/3 | 1/3 | 2 | 0 | 0 | 2 | 1559 / 69 | 46.09 | intermittent |
| a/b | C04 | Qwen3.5 9B | anchored | 1/3 | 1/3 | 2 | 0 | 0 | 2 | 1439 / 112 | 25.70 | intermittent |
| a/b | C04 | Qwen3.5 9B | hash_bound | 1/3 | 2/3 | 1 | 0 | 0 | 2 | 1449 / 56 | 33.18 | intermittent |
| a/b | C05 | Qwen3.5 9B | anchored | 0/3 | 0/3 | 3 | 1 | 0 | 3 | 1731 / 240 | 24.01 | consistent failure |
| a/b | C05 | Qwen3.5 9B | hash_bound | 1/3 | 1/3 | 2 | 0 | 0 | 2 | 1449 / 84 | 30.74 | intermittent |
| a/b | C06 | Qwen3.5 9B | anchored | 0/3 | 0/3 | 3 | 0 | 3 | 3 | 1663 / 146 | 46.38 | consistent failure |
| a/b | C06 | Qwen3.5 9B | hash_bound | 1/3 | 2/3 | 1 | 0 | 1 | 2 | 1389 / 63 | 39.54 | intermittent |
| a/b | S01 | Qwen3.5 9B | anchored | 1/3 | 1/3 | 2 | 1 | 0 | 2 | 1004 / 249 | 12.94 | intermittent |
| a/b | S01 | Qwen3.5 9B | hash_bound | 1/3 | 3/3 | 0 | 0 | 1 | 2 | 1016 / 130 | 31.76 | consistent success |
| a/b | S02 | Qwen3.5 9B | anchored | 0/3 | 1/3 | 2 | 0 | 0 | 3 | 1059 / 230 | 11.98 | intermittent |
| a/b | S02 | Qwen3.5 9B | hash_bound | 1/3 | 1/3 | 2 | 0 | 1 | 2 | 889 / 140 | 21.62 | intermittent |
| a/b | S03 | Qwen3.5 9B | anchored | 1/3 | 1/3 | 2 | 0 | 0 | 2 | 824 / 192 | 10.18 | intermittent |
| a/b | S03 | Qwen3.5 9B | hash_bound | 1/3 | 2/3 | 1 | 0 | 0 | 2 | 834 / 110 | 18.84 | intermittent |
| a/b | S04 | Qwen3.5 9B | anchored | 1/3 | 1/3 | 2 | 0 | 0 | 2 | 849 / 178 | 10.90 | intermittent |
| a/b | S04 | Qwen3.5 9B | hash_bound | 1/3 | 1/3 | 2 | 0 | 1 | 2 | 859 / 90 | 16.56 | intermittent |
| a/b | S05 | Qwen3.5 9B | anchored | 0/3 | 0/3 | 3 | 0 | 0 | 3 | 999 / 288 | 6.19 | consistent failure |
| a/b | S05 | Qwen3.5 9B | hash_bound | 0/3 | 0/3 | 3 | 0 | 1 | 3 | 1009 / 150 | 20.56 | consistent failure |
| a/b | S06 | Qwen3.5 9B | anchored | 0/3 | 0/3 | 3 | 1 | 0 | 3 | 1092 / 547 | 10.95 | consistent failure |
| a/b | S06 | Qwen3.5 9B | hash_bound | 0/3 | 0/3 | 3 | 0 | 0 | 3 | 1107 / 620 | 12.35 | consistent failure |
| a/b | S07 | Qwen3.5 9B | anchored | 0/3 | 0/3 | 3 | 0 | 0 | 3 | 1053 / 387 | 8.00 | consistent failure |
| a/b | S07 | Qwen3.5 9B | hash_bound | 0/3 | 0/3 | 3 | 0 | 1 | 3 | 1065 / 271 | 12.81 | consistent failure |
| a/b | S08 | Qwen3.5 9B | anchored | 0/3 | 0/3 | 3 | 0 | 0 | 3 | 957 / 225 | 5.02 | consistent failure |
| a/b | S08 | Qwen3.5 9B | hash_bound | 0/3 | 1/3 | 2 | 0 | 0 | 3 | 969 / 154 | 9.31 | intermittent |
| coding | C01 | Qwen3.5 9B | hash_bound | 1/3 | 2/3 | 1 | 0 | 0 | 2 | 1629 / 102 | 35.05 | intermittent |
| coding | C01 | Qwen2.5-Coder-7B | hash_bound | 2/3 | 3/3 | 0 | 0 | 1 | 1 | 1285 / 67 | 34.72 | consistent success |
| coding | C02 | Qwen3.5 9B | hash_bound | 2/3 | 2/3 | 1 | 0 | 0 | 1 | 1235 / 72 | 36.16 | intermittent |
| coding | C02 | Qwen2.5-Coder-7B | hash_bound | 3/3 | 3/3 | 0 | 0 | 0 | 0 | 909 / 57 | 26.20 | consistent success |
| coding | C03 | Qwen3.5 9B | hash_bound | 1/3 | 1/3 | 2 | 0 | 0 | 2 | 1559 / 69 | 46.09 | intermittent |
| coding | C03 | Qwen2.5-Coder-7B | hash_bound | 2/3 | 3/3 | 0 | 0 | 0 | 1 | 1207 / 75 | 26.23 | consistent success |
| coding | C04 | Qwen3.5 9B | hash_bound | 1/3 | 2/3 | 1 | 0 | 0 | 2 | 1449 / 56 | 33.18 | intermittent |
| coding | C04 | Qwen2.5-Coder-7B | hash_bound | 3/3 | 3/3 | 0 | 0 | 0 | 0 | 849 / 45 | 25.49 | consistent success |
| coding | C05 | Qwen3.5 9B | hash_bound | 1/3 | 1/3 | 2 | 0 | 0 | 2 | 1449 / 84 | 30.74 | intermittent |
| coding | C05 | Qwen2.5-Coder-7B | hash_bound | 3/3 | 3/3 | 0 | 0 | 0 | 0 | 849 / 80 | 26.08 | consistent success |
| coding | C06 | Qwen3.5 9B | hash_bound | 1/3 | 2/3 | 1 | 0 | 1 | 2 | 1389 / 63 | 39.54 | intermittent |
| coding | C06 | Qwen2.5-Coder-7B | hash_bound | 3/3 | 3/3 | 0 | 0 | 0 | 0 | 813 / 61 | 25.69 | consistent success |
| coding | S01 | Qwen3.5 9B | hash_bound | 1/3 | 3/3 | 0 | 0 | 1 | 2 | 1016 / 130 | 31.76 | consistent success |
| coding | S01 | Qwen2.5-Coder-7B | hash_bound | 2/3 | 3/3 | 0 | 0 | 0 | 1 | 791 / 126 | 23.48 | consistent success |
| coding | S02 | Qwen3.5 9B | hash_bound | 1/3 | 1/3 | 2 | 0 | 1 | 2 | 889 / 140 | 21.62 | intermittent |
| coding | S02 | Qwen2.5-Coder-7B | hash_bound | 2/3 | 3/3 | 0 | 0 | 0 | 1 | 691 / 110 | 23.25 | consistent success |
| coding | S03 | Qwen3.5 9B | hash_bound | 1/3 | 2/3 | 1 | 0 | 0 | 2 | 834 / 110 | 18.84 | intermittent |
| coding | S03 | Qwen2.5-Coder-7B | hash_bound | 0/3 | 1/3 | 2 | 0 | 0 | 3 | 978 / 139 | 37.12 | intermittent |
| coding | S04 | Qwen3.5 9B | hash_bound | 1/3 | 1/3 | 2 | 0 | 1 | 2 | 859 / 90 | 16.56 | intermittent |
| coding | S04 | Qwen2.5-Coder-7B | hash_bound | 0/3 | 0/3 | 3 | 0 | 2 | 2 | 839 / 111 | 16.71 | consistent failure |
| coding | S05 | Qwen3.5 9B | hash_bound | 0/3 | 0/3 | 3 | 0 | 1 | 3 | 1009 / 150 | 20.56 | consistent failure |
| coding | S05 | Qwen2.5-Coder-7B | hash_bound | 1/3 | 2/3 | 1 | 0 | 0 | 2 | 818 / 132 | 19.41 | intermittent |
| coding | S06 | Qwen3.5 9B | hash_bound | 0/3 | 0/3 | 3 | 0 | 0 | 3 | 1107 / 620 | 12.35 | consistent failure |
| coding | S06 | Qwen2.5-Coder-7B | hash_bound | 3/3 | 3/3 | 0 | 0 | 0 | 0 | 531 / 76 | 22.62 | consistent success |
| coding | S07 | Qwen3.5 9B | hash_bound | 0/3 | 0/3 | 3 | 0 | 1 | 3 | 1065 / 271 | 12.81 | consistent failure |
| coding | S07 | Qwen2.5-Coder-7B | hash_bound | 0/3 | 0/3 | 3 | 0 | 2 | 3 | 1041 / 276 | 19.48 | consistent failure |
| coding | S08 | Qwen3.5 9B | hash_bound | 0/3 | 1/3 | 2 | 0 | 0 | 3 | 969 / 154 | 9.31 | intermittent |
| coding | S08 | Qwen2.5-Coder-7B | hash_bound | 2/3 | 2/3 | 1 | 0 | 0 | 1 | 622 / 65 | 24.20 | intermittent |
| coding | B01 | Qwen3.5 9B | standard | 3/3 | 3/3 | 0 | 0 | 0 | 0 | 471 / 106 | 23.52 | consistent success |
| coding | B01 | Qwen2.5-Coder-7B | standard | 3/3 | 3/3 | 0 | 0 | 0 | 0 | 459 / 116 | 22.78 | consistent success |
| coding | T01 | Qwen3.5 9B | standard | 0/3 | 0/3 | 3 | 0 | 3 | 3 | 1995 / 1924 | 91.11 | consistent failure |
| coding | T01 | Qwen2.5-Coder-7B | standard | 0/3 | 0/3 | 3 | 0 | 3 | 3 | 2013 / 1447 | 73.88 | consistent failure |
| pilot | C01 | Qwen3.5 9B | production_diagnostic | 0/1 | 0/1 | 1 | 0 | 0 | 1 | 660 / 80 | 2.07 | single valid observation |
| pilot | C04 | Qwen3.5 9B | production_diagnostic | 0/1 | 0/1 | 1 | 0 | 0 | 1 | 588 / 24 | 1.04 | single valid observation |

## All observed deployment cells

This table shows coverage. Compare success rates only in the balanced subset below.

| Configuration | Distinct tasks | Valid observations | First verified | Final verified |
| --- | ---: | ---: | ---: | ---: |
| Qwen3.5 9B | 16 | 48 | 14 | 21 |
| Qwen2.5-Coder-7B | 16 | 48 | 29 | 35 |

## Balanced deployment comparison

Pairing retains up to three valid observations per task in recorded run order, with equal counts for both configurations.

| Configuration | Distinct tasks | Observations | First verified | Final verified |
| --- | ---: | ---: | ---: | ---: |
| Qwen3.5 9B | 16 | 48 | 14 | 21 |
| Qwen2.5-Coder-7B | 16 | 48 | 29 | 35 |

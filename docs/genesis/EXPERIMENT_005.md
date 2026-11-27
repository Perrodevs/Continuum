# Genesis 005 · Verified Intelligence

**Outcome: FAILED.** Continuum independently created a proposed test file, but its candidate failed both mandatory checks. Three correction iterations produced no additional approved file. The engine withheld full verification and preserved the failure on restart.

## Setup

The isolated branch `experiment/genesis-005` started from validated AutoCompact commit `b7a0faec7f26674ffb26fa5f12ff866916b5cf1d`. Continuum 0.4.3 Alpha ran through the native Agent interface with Qwen3.5 9B in LM Studio at 8,192 tokens. The original target was `terminalLabel` in `src/runtimeView.ts`. The objective asked for tests of active-state precedence and input order, strict TypeScript and Node TAP runs, and independent verification. The supervisor added only a minimal Node declaration fixture in the disposable clone. Continuum authored `tests/terminal-label.test.mts`.

The first form submission included a literal relative triple-slash directive in the natural-language objective. Path validation rejected it before model dispatch. The supervisor rephrased the instruction without embedding that source syntax.

## Evidence and corrections

| Stage | Outcome | Duration | Estimated input | Provider input / output |
| --- | --- | ---: | ---: | ---: |
| Initial model plan | One test file and two exact commands reached review | 32.953 s | 4,800 | 1,908 / 1,297 |
| Correction 1 | The schema still demanded creation of the existing file | 34.489 s | 5,212 | 2,077 / 1,349 |
| Correction 2 | Unified patch rejected before approval | 46.371 s | 4,725 | 1,739 / 1,956 |
| Correction 3 | Unified patch rejected before approval | 9.359 s | 4,725 | 1,739 / 260 |

The native tool-assisted requests totaled eight provider calls. The measured wall interval from initial model-run creation through the final failed iteration was 459 seconds, including supervisor interaction and reloads. Provider counts are the values recorded for each structured response. The app kept its four-iteration cap.

The supervisor reviewed and individually approved the first generated file in the disposable clone to exercise the correction workflow. Both commands then used separate exact approvals and snapshots inside offline Alpine ARM64. The static run used TypeScript 5.9.3, returned exit 2 in **3.703 s**, and reported TS2614 for an invalid named import and TS2304 for the unavailable Deno global. The Node 24.22.3 TAP run exited 1 in **2.932 s** before the seven proposed cases registered. It passed zero assertions. TAP reported a failed file-load subtest. Both guest runs recorded verified cleanup.

Independent source review found that the candidate exercised the real production utility, used Deno in a Node task, and expected an invented active state. Mutation testing was not run because there was no passing generated baseline. No independent sign-off was recorded. After the first correction exposed a schema defect in Continuum, the supervisor updated the application to offer a specific edit or unified patch and restored the same experiment profile and iteration history. Both later proposals were correctly blocked as malformed unified diffs.

The original file SHA-256 is `7414f828c6019959803d94710e9e8b4b4b22ea6994fee582676a6ba3385fb43a`. Static execution `f3db1b84-9d4c-4689-af84-6eed1647228e` and test execution `372fa270-cc43-43c6-bcc8-259c4d668c7c` remained local. The production target was untouched.

## Recovery and next work

The supervisor compacted context once and quit the app. After relaunch the native interface restored the final failed objective at iteration 4/4, previous objective records, checkpoint **#6** and both failed executions. SQLite schema 010 passed integrity and foreign-key checks. Exactly two execution rows remained and no failed command replayed. Genesis 004 retains its original artifact and PARTIAL result.

Keep the experiment branch and its generated file isolated. A future experimental fix should improve the reliability of structured file edits while preserving individual approvals and the strict verification checks.

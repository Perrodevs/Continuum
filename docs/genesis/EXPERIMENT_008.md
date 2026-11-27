# Genesis 008 · Focused Intelligence Validation

**Experiment FAILED. Task A FAILED. Task B FAILED.** Neither task met its independent acceptance criteria. The engineering milestone is partial. No generated correction or test was merged.

## Conditions

Fresh disposable clone on experiment/genesis-008, baseline f32634725313adf08067f796d4c4fe473bdd8d69. Two separate sessions in the native Genesis 008 application profile used the same Qwen3.5 9B model, LM Studio, an effective 8,192-token window, and the existing offline Alpine ARM64 VM. The supervisor supplied a deliberately incorrect fixture for A and the minimal local Node typings. For B the model received the actual target and coverage objective, without replacement code or expected assertions. Decisions used individual native approval and review controls. No guest networking or changes to the original production source were required.

The native experiment used the development build with declaration inspection, mandatory-reference preflight, reduced correction source allocation, a 3,072-token diagnostic reserve and length-signal telemetry. The final build also binds the single-line diagnostic anchor in the schema and checks it in Rust, sizes the reserve against measured remaining capacity, handles extra provider metrics, checks dependency hashes and supports recording a negative mutation review. These refinements are covered separately by regression tests. They did not earn experimental credit or restart the model’s allowance.

## Task A · Localized compiler diagnostic

The deliberately defective fixture passed a string where the observed function signature required a number. In the first run, proposal validation rejected the output with a combined size/sensitive-pattern diagnostic. This message cannot identify the exact trigger. On reformulation, the model reproduced the controlled fixture verbatim, which the supervisor reviewed and approved to collect compiler evidence. Its SHA-256 was dccee94ecee6698e8b8b8fa2bb93680fd3665dbe5031353f4d1925265749d18c. Reproducing it was setup, not a correction.

The separately approved strict TypeScript command in offline Alpine exited 2 in 3.323 s. It located TS2345 at tests/measurement.test.mts:5:55. Execution 6b2eaaca-9c16-4425-b591-9a8704a537db and journal e3585529-37d3-4aab-8588-fc55c1c0c35f recorded verified cleanup. The inspector and planner had the actual declaration, reviewed source hash and failed command. Three subsequent structured generations failed anchor matching; two were charged to diagnostic and one to preflight. The next substantive request was refused. Zero repairs were applied. No corrected static or TAP run was possible. Whether Qwen can provide a valid replacement when the anchor is bound by the final implementation remains unverified.

## Task B · Independent terminalLabel tests

The model retrieved the production function and local declarations. Its first candidate omitted a required declaration link for node:assert. Preflight rejected it without writing. The next candidate failed the existing TypeScript safety policy. Its combined diagnostic does not distinguish a suppression, explicit any or dynamic evaluation. On the next iteration Qwen proposed a file containing ambient module declarations and no tests or production import. The supervisor requested changes. That file (proposed SHA-256 440037e205c464ddabe3d38f23b004d6a1c6fa2178bda8212405ffcbf5a773a7) was never applied. One further generation omitted the declaration link for node:assert/strict. Preflight rejected it and the stage limit blocked further dispatch. There was no executable B contribution, no B compiler or TAP result and no B mutation verdict.

## Native planning records

Input/output columns are provider counts for the structured generation only. Request counts include inspections. Reported output includes whatever LM Studio counted; the native attempt rows did not report separate reasoning tokens. A generated response passed to validation is not evidence of a particular provider finish reason.

| Task and run.attempt | Charge | Provider requests | Duration s | Estimated input | Output reserve | Reported in / out |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| A 1.1 | initial | 2 | 20.146 | 5,489 | 2,048 | 2,369 / 694 |
| A 2.1 | planning | 2 | 9.493 | 4,454 | 2,048 | 1,910 / 298 |
| A 3.1 | diagnostic | 2 | 10.404 | 4,393 | 3,072 | 1,518 / 378 |
| A 3.2 | preflight | 1 | 7.532 | 4,482 | 3,072 | 1,541 / 353 |
| A 4.1 | diagnostic | 2 | 10.029 | 4,407 | 3,072 | 1,531 / 249 |
| B 5.1 | initial | 2 | 23.811 | 5,308 | 2,048 | 2,147 / 1,011 |
| B 5.2 | preflight | 1 | 10.788 | 5,476 | 2,048 | 2,200 / 499 |
| B 6.1 | preflight | 2 | 9.929 | 4,395 | 2,048 | 1,788 / 358 |
| B 7.1 | planning | 2 | 23.584 | 4,568 | 2,048 | 1,850 / 930 |

Each attempt charged 214 estimated tokens for local dependency observations. A used nine model requests and 57.604 s of recorded planning, including 27.965 s for the three rejected repairs. B used seven and 68.112 s. First run creation to last recorded update was approximately 440 s for A and 114 s for B; this includes supervision and a UI-controller interruption. Neither interval is a successful task-completion benchmark. No provider-length termination was recorded in 008. Genesis 007 did receive length signals; its missing per-truncated-response counts prevent attribution to reasoning or exact internal token consumption.

## Independent mutation and restart checks

Controlled regression first used a small synthetic suite. Its fallback mutation was detected and its reversed-order mutation survived. In a separate replay of the unmodified Genesis 007 test hash, the offline VM discovered five tests on each copy. Control passed in 3.141 s (execution 0973ba37-c4af-4537-a005-8edcc5515ccf), fallback substitution produced an assertion failure and exit 1 in 3.151 s (ee65b350-b3fd-4714-a64f-32669e52258f), and reversed active-state selection survived in 3.120 s (0cb0c56c-253b-444c-8c6a-aff63fcac2dd). These used supervised integration fixtures and the application's snapshot, approval and execution APIs, separately from the native A/B sessions. The original production and experimental target hashes both remained d4f0f404ce2c35aacdb9a1590036dffae9474a012fa8f5a55ad5cd6e40c2367b. All variants were made in temporary copies. No raw host test execution was used for mutation verdicts.

After quitting and reopening the native application, the active B session reopened at its failed third iteration. SQLite retained both sessions, their nine attempt records, the original failed VM execution and clean shutdown checkpoint. No second execution appeared. The experimental database reported user_version 10, integrity OK and no foreign-key violations.

## Interpretation

005 and 006 each applied a candidate with zero passing runtime cases. 005 lost two corrections to malformed diffs; 006 ran out of iterations before receiving compiler feedback. In 007 five runtime cases passed but strict checking and order mutation coverage failed; length stops occurred on correction. In 008 missing declaration links were blocked before application, and real compiler feedback reached Qwen with room for longer output. The measured remaining failures involved literal anchor matching and confusion between declaration context and executable test content. This trial does not isolate the relative contribution of model and orchestration. A future controlled comparison can freeze the final schema, task, reviewed snapshots and evaluator before comparing a coding-specialized local model. Release 0.5.0 can proceed with documented limits and mandatory independent review.

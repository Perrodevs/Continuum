# Genesis 006 · Precision Intelligence

**Outcome: FAILED.** Qwen authored a three-case test in the disposable clone. Strict TypeScript and Node both failed before any behavioral case ran. Independent review also found an incorrect expected value. The experiment exhausted its initial attempt and three supervised corrections. The native inspector disabled further corrections at 4/4. Zero model-generated precision corrections were applied after verification. The supervisor neither edited the candidate nor started a fresh run to reset the limit.

## Setup and planning

Continuum 0.4.4 Alpha, Qwen3.5 9B (4-bit MLX), LM Studio, 8,192 tokens. The workspace on experiment/genesis-006 started at 5b1b4cf. The supervisor supplied only the same minimal Node declaration fixture used for Genesis 005, renamed genesis006-node.d.ts. The native run used a development snapshot of 0.4.4. Final schema-repair and reviewed-hash schema constraints were covered separately by regression checks.

| Iteration | Review outcome | Duration | Input estimate | Provider input / output |
| --- | --- | ---: | ---: | ---: |
| 1 | TypeScript policy rejected candidate before registration | 39.196 s | 4,990 | 2,039 / 1,501 |
| 2 | Same policy rejection | 33.215 s | 5,665 | 2,276 / 1,349 |
| 3 | Review requested changes for an invented package, a private constant and an unsupported state | 22.909 s | 4,621 | 1,858 / 889 |
| 4 | Individually approved in the disposable clone to collect compiler and runtime evidence | 14.404 s | 4,953 | 2,125 / 560 |

Seven provider requests were recorded. The four planning stages took 109.724 s in total. The three correction iterations accounted for 70.528 s. Each stage charged 361 estimated tokens for declaration observations. The first two policy decisions share a diagnostic covering multiple prohibited constructs. That message alone cannot establish which construct triggered each rejection.

## Execution and review

The individually approved commands used disposable copies of src/runtimeView.ts, tests/genesis006-node.d.ts and tests/terminal-label.test.mts with guest networking disabled. The applied candidate SHA-256 was daa40a5816c42c62a5210bee19832fcd20bed81334680cd8a47865e0256a51e2.

- Strict TypeScript 5.9.3 exited 2 in 3.534 s. The reference inside tests/terminal-label.test.mts resolved relative to its containing directory, yielding tests/tests/genesis006-node.d.ts (TS6053). The missing declaration fixture left the Node imports unresolved. The production module import src/runtimeView was also unresolved (TS2307).
- Node 24.22.3 exited 1 in 2.497 s. The bare specifier made Node search for a package named src. TAP reported one failed file-load subtest, zero passes and zero executed behavioral cases. The review preview required three passing tests.
- Independent review found that activeStates is private and that the input array begins with preparing, the first active state. The generated assertion expected running followed by a space. Fixing import resolution alone would leave errors. Mutation testing requires a passing baseline and was skipped.
- After quitting and relaunching the native application, checkpoint 2, the applied file, 4/4 attempts and both failed execution IDs were present. Both cleanups were verified. SQLite user_version was 10, integrity_check returned ok and foreign_key_check returned no rows. The execution IDs before and after restart were identical.

## Comparison and implication

Genesis 005 reached review on the initial candidate, failed static and runtime verification, then lost two correction attempts to malformed unified patches. Genesis 006 surfaced source declarations and required no hand-authored diff from the model. Its four planning attempts consumed the entire iteration budget before the first strict check. Its failure provides evidence of incorrect import grounding and expected behavior, alongside a scheduling limitation in the correction workflow. It provides no live comparison of post-verification edit success. A controlled comparison against a coding-specialized local model would be useful after keeping the source evidence and correction scheduling constant.

A future trial should reserve part of the same three-correction allowance for compiler feedback. Previous experiment records and the running application's original workspace were preserved. The generated contribution is local to the experimental clone.

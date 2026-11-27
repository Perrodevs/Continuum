# Genesis 004 · Continuity under pressure

**Status: PARTIAL.** Continuum authored a test, applied the individually approved file, and verified seven passing tests in the offline TypeScript guest. The generated contribution also has TypeScript diagnostics and remains an experiment artifact.

## Setup

Fresh disposable `experiment/genesis-004` clone at `86c98e48848a39b7c1733af70ac3c5d063e94c40`, separate macOS application profile, Continuum 0.4.2 Alpha, and Qwen3.5 9B through LM Studio at 8,192 tokens. The supervisor loaded 72 synthetic development notes into the disposable conversation to reproduce pressure efficiently. The notes contained no approvals, proposals, or execution records. Planning, approval, file creation, isolated execution, task verification, compacting, and recovery were observed through the native application.

The objective was to add independent tests for the existing `storageLabel` utility, retain the production file unchanged, and run exactly `node --test --test-reporter=tap tests/storage-label.test.mts` at the project root.

## Planning and pressure

| Attempt | Outcome | History before → admitted, estimated | Active input, estimated | Provider in / out | Duration |
| --- | --- | ---: | ---: | ---: | ---: |
| 1 | Rejected on structure or resource limits | 27,214 → 255 | 5,121 | 1,808 / 492 | 19.626 s |
| 2 | Automatic correction, same rejection | 27,214 → 255 | 5,246 | 1,844 / 116 | 2.639 s |
| 3 | Accepted after a shorter objective and enabling native reads | 27,214 → 669 | 5,197 | 2,052 / 1,055 | 27.079 s |

There were three planning attempts and four provider requests. The final attempt included native source inspection. The first two attempts shared a snapshot. The accepted attempt used a second snapshot. After verification, the supervisor created a third, manual snapshot through Context Inspector. The third snapshot captured task, proposal, and execution evidence. These are synthetic history estimates and observed provider metrics, with no measurement of live cumulative generation or memory.

## Contribution and independent verification

Continuum generated one new file, `tests/storage-label.test.mts`. It imports the real production function and asserts literal labels. New coverage includes FTS failure and explicit schema failure precedence. Some cases overlap existing tests. The plan requested schema and FTS coverage. The generated file checks an omitted FTS status in a report with foreign-key errors, but omits the healthy null-FTS case requested in the original prompt.

The supervisor inspected and individually approved the generated diff, selected the two snapshot inputs, and separately approved the exact offline Node TAP command for one invocation. The runtime required seven passing cases. It ran **7, passed 7**, exited **0**, and verified guest cleanup in **4.031 s**. The TypeScript profile used Alpine ARM64 and Apple Virtualization with guest networking disabled. Execution `24a0cbce-37b4-4de9-873f-045db9533a5f` links to operation journal `06a6f22b-f6cb-45a1-ab98-59b03a2727f6`. File SHA-256 is `ba1336c4156ea524e6e755b1f938ee7dc8745ef993dd01517527c6daa1cf491d`.

A separate disposable Node 26.13.0 fixture ran the exact generated tests against the unchanged baseline. All seven passed. Removing the FTS failure condition caused one test to fail and produced exit 1. The mutation changed only the independent fixture. A standalone TypeScript check reported that the test references the non-exported `Summary` type and passes `undefined` to a signature that accepts `Summary | null`. Local Node declarations were also absent in this check. Node's type stripping allowed the TAP run, so runtime success establishes behavior coverage but does not establish TypeScript correctness.

## Recovery

The native session reported the task as verified against journal evidence and created checkpoint **#6**, “Agent task evidence verified.” After quit and relaunch, the recovered session showed the same completed task, same terminal result, and three context snapshots. SQLite schema 009 passed integrity and foreign-key checks. The profile retained all 72 original messages, both planning runs, and exactly one execution record. The generated file stays in the disposable clone. The original source tree did not receive it.

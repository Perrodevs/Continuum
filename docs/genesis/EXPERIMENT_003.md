# Genesis 003 · First verified contribution

**Status: SUCCESS for this fixture.** Continuum 0.4.1 Alpha generated and applied one independent TypeScript test file through its native Agent interface. The experiment used Qwen3.5 9B in LM Studio at 8,192 tokens, a fresh disposable clone, a separate local application profile, and the offline Alpine ARM64 TypeScript runtime.

The clone was based on `d94f817c73c3d4599996e0a6acd716f5433bd185` plus the preceding Genesis 002 documentation commits. The generated contribution is confined to the local `experiment/genesis-003` branch, commit `25ec0be6f040019c6906fd00acc6e31c4cc66a41`. The original checkout does not contain the test.

## Review and execution

- Qwen inspected the relevant source and prior test evidence. It produced one valid file proposal in one attempt, with zero corrections. The plan took **10.987 s**, estimated **4,399 input tokens**, and recorded **1,771 input and 349 output tokens** from LM Studio for the structured request.
- The explicit requirement registry created the exact Node TAP command proposal. The model authored the complete test file. The supervisor reviewed the diff and assertions, approved the file, selected the two snapshot inputs, then approved the command separately for one run.
- The generated file imports `tokenLabel` from `../src/integrityView.ts` and has three exact assertions in two tests. It checks both recognized labels and the fallback for an unknown string. It does not reimplement the function. It omitted an additional no-argument assertion requested in the experiment prompt. The existing suite already covers that case. The plan also predicted TAP 14 and the actual guest emitted TAP 13. Actual TAP and journal results determine pass/fail.
- Guest execution returned exit **0**, discovered **2 tests** and passed **2**, with verified cleanup. The operation took **3.525 s**. The two selected files were the generated test and the unchanged production module. The guest had networking disabled, 1 vCPU and 1,024 MiB allocated RAM.
- Execution `ffe2a0e6-6f4f-421e-8ee6-d986e763e92e` is linked to journal operation `1f956b78-dea4-4f9e-9143-a4f7923b0ddb`. The generated file SHA-256 is `c87d6a7d9b34ec570f67b19f67ea128d34032bdf4fb71d59cfdd0e09413a232c`.

## Independent verification and recovery

An independent Node 26.13.0 run used a separate disposable copy and passed both tests against the exact baseline module. Replacing the known model label caused the first assertion group to fail. Replacing the fallback caused the second test to fail. Each mutation run discovered two tests, failed one and exited 1. The mutation run exercised the tests on the host rather than the guest. It changed only the separate fixture, never the experimental or original checkout.

The task was marked verified against its journal evidence. Checkpoint **#6** recorded the completed contribution. After a clean quit and restart, Agent restored its completed state, Terminal restored the same successful execution, and SQLite contained one execution record with no replay. SQLite schema 009 passed integrity and foreign-key checks. The validated guest and approvals remained the normal execution path.

[Reviewed native Terminal capture](../images/genesis-003-terminal.jpg)

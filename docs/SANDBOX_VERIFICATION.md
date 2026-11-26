# Sandbox verification

| Check | Status |
| --- | --- |
| Host hardware support and no-device diagnostic configuration | Observed via compiled Swift probe |
| Boot artifact path and hash rejection | Observed with missing, symlink and incorrect-hash fixtures |
| Snapshot path scope, selected bytes, stale review, permission, policy, discard and restart | Automated host-side tests |
| Start/stop a Linux guest with trusted boot artifacts | Verified using the locally signed developer helper |
| Guest cannot see synthetic host-only paths or credentials, network stays offline, writes remain isolated | Verified for the fixed guest diagnostic and synthetic host sentinel |
| Guest command produces stdout, stderr and genuine exit status; user cancellation and timeouts stop all work | Verified for the fixed diagnostic. Pending in the production app |
| Cleanup and recovery prove whether interrupted work ended, with explicit review and no replay | Snapshot non-replay and developer journal reopen verified. Application-owned guest crash recovery pending |
| Calculator executes inside the verified guest and saves actual results | One test passed in the developer integration and evidence was retained on reopen. Native execution remains blocked |

Use synthetic credentials and files only. Capture failures as evidence. A passing host-side check does not qualify a guest for admission.

## Verified developer run

Five real guest runs exercised the fixed suite, timeout, cancellation during execution, output limits and nonzero status. In all five, Virtualization reported stopped. The suite recorded six diagnostic tests and one actual calculator unittest, exit 0. A separate fixture returned exit 7 with distinct stdout and stderr. In the timeout and cancellation tests the workload had started; the helper reached stopped within approximately 23 ms and 35 ms of requesting stop. Output overflow rejected the diagnostic result and never reported test success.

The live Rust Qwen fixture linked a hash-checked calculator copy to the reviewed proposal. It recorded the verified test and a checkpoint in a disposable database, then reopened it and verified the record without replay. Application interruption while managing a real guest, terminal streaming, pre-launch user cancellation and production per-command approval remain unverified.

## Runtime Integration results

The Rust coordinator ran eight independent Python assertions and a separate Qwen3.5 9B run with one generated test plus the same eight assertions. Both runs returned exit 0 and verified cleanup. A repeat with four generated tests reported twelve passing tests and verified cleanup. A second real workload checked the UID/GID, readonly imported files, console protection, absent host indicators and loopback-only networking. Streaming, pre-start cancellation, repeated cancellation, timeout, output truncation, duplicate starts, stale hashes and revoked workspace permission were exercised. The crash fixture exited its coordinator with a guest running. Recovery preserved partial output, kept the state interrupted, verified cleanup from the helper receipt and refused replay.

## Runtime Expansion

The standalone application coordinator verifies Python task store persistence, Node.js utility tests, TypeScript checking and independent tests, approval hashes, artifact conflicts, real streamed output and no replay. See [testing](TESTING.md).

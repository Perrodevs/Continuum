# Sandbox verification

| Check | Status |
| --- | --- |
| Host hardware support and no-device diagnostic configuration | Observed via compiled Swift probe |
| Boot artifact path and hash rejection | Observed with missing, symlink and incorrect-hash fixtures |
| Snapshot path scope, selected bytes, stale review, permission, policy, discard and restart | Automated host-side tests |
| Start/stop a Linux guest with trusted boot artifacts | Pending authorized guest setup and native entitlement validation |
| Guest cannot see synthetic host-only paths or credentials, network stays offline, writes remain isolated | Pending real guest |
| Guest command produces stdout, stderr and genuine exit status; user cancellation and timeouts stop all work | Pending production guest adapter |
| Cleanup and recovery prove whether interrupted work ended, with explicit review and no replay | Snapshot non-replay verified; guest behavior pending |
| Calculator executes inside the verified guest and saves actual results | Blocked |

Use synthetic credentials and files only. Capture failures as evidence. A passing host-side check does not qualify a guest for admission.

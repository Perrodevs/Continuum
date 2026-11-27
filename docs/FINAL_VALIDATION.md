# Final validation · Continuum 0.3.2 Alpha

Native checks use a distinct locally signed debug application and a disposable schema 8 profile. The production bundle is built separately. The captures and their index are in the ignored local screenshots/0.3.2-final-validation folder.

| Screen or workflow | Direct native observation |
| --- | --- |
| Chat and Models | Qwen responded, streamed, regenerated and cancelled. Renaming was saved. A reopened profile retained the conversation. The native model button switched to Ollama SmolLM2. The compatible endpoint passed a live backend fixture. |
| Context Inspector | Pre-request breakdown, provider counts, and memory and compaction sections were visible. Retrieval and compaction were covered programmatically. |
| Agent and Workspaces | Registered a disposable project and enabled scoped reads. Qwen proposed two files and one Python command, with a persisted checkpoint. Plan switched to Act and showed an exact diff. The first test accidentally reimplemented the function. A second iteration imported the real implementation and added positive and negative cases. Both files were approved individually, applied, and verified by hash. |
| Permissions, Memory Core, Checkpoints, Settings | Navigation and initial controls inspected. Permission audit recorded the read grant. Restore and validation were disabled with no backup selected. |
| MCP Servers | Placeholder with no transport or connections. |
| Diagnostics, Sandbox Manager, Runtime Profiles | Schema 8 and three verified runtime layers visible. Rust unavailable. Guest CPU, memory, output and timeout limits exposed. |
| Recovery tools | Created, validated and restored a backup through native Settings in the disposable profile. Continuum created a safety backup and revoked workspace access. Execution history, reports, task evidence and checkpoint persisted. Abrupt interruption was exercised separately by automated scenarios. |
| Terminal and reports | Verified the missing-input error and prepared the read-only calculator snapshot. Approved and started python3 -m unittest once through Terminal. Alpine returned exit 0, two passing tests and verified cleanup. Reviewed and published JSON, Markdown and TXT from native report previews. |

The native baseline exposed a Composer/status overlap, a misleading command label and a Terminal loading state that read as missing setup. Changes reserve space for the composer and keep scrolling within the drawers. Runtime labels distinguish readiness from errors. Scheduled Terminal polls no longer overlap and stale results are ignored. Mode controls expose the pressed state. The file diff is brought into view and focused when it opens. Distinct sibling keys keep the change and task drawers from accumulating copies during Agent refreshes.

The real-guest scenarios cover all three report formats, review without publication, destination conflicts, published hash or JSON identity, expiry, scope revocation, cancellation, timeout, changed inputs and no automatic replay. A concurrent run during builds consumed the short TypeScript timeout before fixture output. The final suite is run serially.

The synchronized Runtime Expansion baseline is 725ec593df3208f80d70324364a4766007f87cc8 on the private feature/sandbox-engine branch. Validation commits stay local.

The rebuilt UI visually separated the composer from its status bar at 2480 × 1640 and was exercised with the native window zoom to 3600 × 2090. The disposable profile reopened with the renamed conversation, alternate model and pending Agent plan intact. [Performance](PERFORMANCE.md)

## Native acceptance result

The disposable profile recorded a single Python execution. Its reviewed snapshot contained the two individually approved source files, the network was disabled, and the expected and observed counts were both two. Terminal showed completion at 2,880 ms. All three report files match their recorded SHA-256 hashes. Task verification wrote its own journal evidence, and checkpoint 11 was created from the native Checkpoints screen. Restart preserved the execution without replay. Restoring the native backup preserved the same evidence and revoked read and write grants for the disposable workspace.

The native end-to-end execution was Python. Node and TypeScript execution and the negative lifecycle cases, including abrupt termination, are verified through the real-guest coordinator regressions. The production bundle and the locally signed native validation build were verified separately.

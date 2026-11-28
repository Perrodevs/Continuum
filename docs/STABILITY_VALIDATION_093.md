# Continuum 0.9.3 · Stability verification

This pass used a local Apple Silicon build and the dedicated Continuum Stability Check profile. The projects and preferences were synthetic. The earlier [functional validation](NATIVE_FUNCTIONAL_VALIDATION_093.md) remains historical evidence.

| Workflow | Expected result | Observed native result |
| --- | --- | --- |
| Provider status on focus | A failed catalog request changes the status, records the time, and clears stale model availability. A recovered provider returns to online. | The loopback test server returned HTTP 503 and then recovered to HTTP 200. Reopening the app window updated the title bar, Models, and System Health without a manual scan. The timestamp reflected each check. LM Studio stayed running. |
| Exact Agent approval | A proposal contains exactly the supplied bytes, requires separate approval, and passes an independent test. | Qwen3.5 9B proposed `trail-note.md` in one run. The preview SHA-256 matched the requested 12 bytes, including exactly one final LF. Plan and Act without a scoped write grant blocked approval. The exact approval and Apply controls created the file. |
| Offline execution | The approved Python operation uses only selected inputs, runs at least one test, and verifies cleanup. | One signed guest operation ran `python3 -m unittest` on the copied file and a prewritten independent byte-comparison test. Exit 0, one passing test, 2,035 ms, network disabled and verified cleanup. The inspector showed both mandatory checks passed and the run was fully verified. |
| Agent restart | The completed task and its checkpoint and command receipt remain visible. The operation never repeats. | The reopened app showed completed, checkpoint #2 and the same exit, duration and cleanup receipt. SQLite contained one command before and after restart. Temporary workspace permissions were revoked. |
| Supersession and deletion | The newer preference replaces the old one. After forgetting, a reference to old history can't silently re-create it. | Explicit memory saved purple and then replaced it with blue. Memory Core showed only the active blue preference. After forgetting and restarting, the old chat text remained visible. `Remember this.` asked for clarification. SQLite showed zero active memories and two protected source rows. |

The discarded-memory behavior was also exercised by the automated retained-chat and late-write tests. Draft isolation, new chat, missing-model retry and context-budget retry were verified independently on a local native build. The optimized app built and launched for this pass. SQLite integrity passed on the disposable profile with schema 015 and zero foreign-key violations.

Thirty frontend and 185 Rust tests passed with Voice excluded from this pass. All 11 real guest integration scenarios passed serially in 131.05 seconds, including exact bytes, runtime lifecycle, and interrupted execution. Formatting, strict Clippy and secret scanning passed.

The explicit exact-content check covers one requested creation and a JSON string. Model reliability for arbitrary natural-language requirements, signed distribution, spoken accessibility and other open release gates remain subject to the [release matrix](RELEASE_READINESS.md). Voice remained hidden. Public release is outside this validation.

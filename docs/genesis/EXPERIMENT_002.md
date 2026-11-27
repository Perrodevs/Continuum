# Genesis 002 · Adaptive Context & First Verified Contribution

**Status: FAILED.** The benchmark finished and the final supervised correction was later submitted through native Agent. The plan arrived without the exact requested test command. Continuum rejected it before proposal review. No contribution was applied, approved or executed.

The experiment uses an isolated native 0.4.0 Alpha profile (SQLite 009) and a disposable clone at d94f817c73c3d4599996e0a6acd716f5433bd185 on `experiment/genesis-002`, with no Git remote. The separate native profile was configured for Qwen3.5 9B via LM Studio at 16,384 tokens, which reached proposal review in the benchmark. Only the disposable workspace was granted read access.

| Native stage | Outcome |
| --- | --- |
| Initial objective | Rejected before model dispatch. The preflight interpreted the requested relative module import as a workspace target and rejected its parent component. |
| Reformulated objective | Named the actual production file and existing tests using workspace-relative paths. Required a real import and the exact supported Node TAP command. The structured plan failed schema validation in 14.926 s. Input estimated/reported 5,405/2,032 and output reported 527. |
| Automatic model correction | Failed the same schema validation in 9.907 s. Input estimated/reported 5,533/2,066 and output reported 475. |
| Last model correction | Resumed run #2 at 16,384 effective tokens, with zero automatic corrections. Run #3 spent 19.588 s. Input estimated/reported 4,932/1,812 and output reported 726. The response passed schema decoding and failed the explicit-command check. No additional attempts were submitted. |

The reformulated request named `src/integrityView.ts` as the workspace input and described the import as a source-code requirement. The preflight continued to enforce workspace path rules. The final validation message demonstrates that processing reached the exact-command check. It does not establish whether the rejected response contained useful file content. The response was never admitted into the proposal queue.

SQLite 009 passed integrity and foreign-key checks. There were zero proposals, approvals, or runtime commands. The disposable clone stayed clean at the baseline commit. With no admitted contribution, there was no applicable file approval, offline VM run, independent test result, or mutation result. The benchmark was not repeated.

Checkpoint #1, **Genesis 002 · final plan rejected**, was created from the native interface. After restart, Agent showed the same validation error and Checkpoints showed the saved entry alongside the clean shutdown checkpoint. LM Studio was restored to 8,192 context tokens, four parallel slots, and the original one-hour TTL setting. The validation screenshots are ignored by Git.

# Agent reliability benchmarks

Run the standard Rust suite for the deterministic checks and the opt-in fixture for a live comparison.

```sh
cargo test --locked --manifest-path src-tauri/Cargo.toml
CONTINUUM_PLANNING_TRIALS=3 cargo test --locked --manifest-path src-tauri/Cargo.toml agent::tests::live_genesis_001_planning_regression -- --ignored --exact --nocapture
```

The fixture uses a disposable workspace, the production tokenLabel source, the existing tests, the same 96 unrelated documents, Qwen3.5 9B and LM Studio at 8,192 tokens. It checks admission, exact command preservation, zero pre-approval writes, and retention after reopening. It deliberately stops before execution. The deterministic suite separately tests invalid JSON, malformed fields, an interrupted outline with revoked permissions, import specifiers, conflicting and unsupported commands, and existing single/multi-file approval and execution flows.

| Run | Admission | Corrections | Planning duration | Structured estimated / reported input | Provider output |
| --- | --- | ---: | ---: | --- | --- |
| 0.4.0 historical 8K comparison | Rejected in the context benchmark. An earlier 8K regression reached review. | 1 | 24.18 s for the rejected benchmark | 3,941 / 1,451 first request | 528 + 425 |
| 0.4.1 trial 1 | Review | 0 | 11.765 s | 2,899 / 1,085 | 365 |
| 0.4.1 trial 2 | Review | 0 | 12.469 s | 2,899 / 1,085 | 560 |
| 0.4.1 trial 3 | Review after outline validation failed once | 1 | 19.882 s inclusive of both attempts | 2,899 / 1,085, then 3,024 / 1,121 | 501 + 373 |

Three of three admitted plans preserved the exact command. Trial 2 described Deno in its outline despite the Node requirement. That result counts as admission only, not semantic or execution success. The constrained exact-file schema required an estimated 445 tokens, compared with 1,115 for the broader 0.4.0 schema in the historical fixture. Native inspection usage is excluded from provider totals because the planner does not receive equivalent reported usage for that call. No new context-size benchmark was run.

After tightening literal command parsing to reject extra arguments, a separate smoke trial at 8,192 tokens reached review in 14.175 s with no correction. Continuum estimated 2,899 input tokens and LM Studio reported 1,085 input and 596 output. The outline suggested another reporter, but the executable proposal still contained only the exact user command. This confirms that the outline remains advisory and the command registry controls the approved command.

# Personality Validation 001 · Continuum 0.7.0 Alpha

The shared preview entry point was exercised with the installed Qwen3.5 9B 4-bit MLX model in LM Studio, loaded at an observed 8,192 tokens and a single slot. The seven synthetic prompts were identical for all five presets. They cover debugging, learning, everyday chat, factual brevity, a failed mandatory check, uncertainty and Spanish. One additional case used a custom Spanish preference and numbered formatting with an English question. The test started each preview explicitly. It did not create conversation, memory, tool or execution records. [Raw prompts, outputs and receipts](benchmarks/personality-validation-001.json)

## Live results

The first 36 requests exposed a real LM Studio alias bug in metadata lookup. All reached the 320-token limit, three with partial visible output. Discovery now matches the exact loaded instance alias before falling back to an installed key. It can recover the advertised context and reasoning controls without switching the user's model. The repeated matrix used the same prompts and cap. All 36 yielded visible text and 21 completed.

| Preset | Completed / requested | Estimated style tokens |
| --- | ---: | ---: |
| Engineer | 6/7 | 130 |
| Friendly | 4/7 | 103 |
| Minimal | 5/7 | 135 |
| Futuristic | 3/7 | 112 |
| Mentor | 3/7 | 145 |
| Custom | 0/1 | 190 |

All five gave the correct byte count in the factual case. In the timeout case, all five started by acknowledging the cause could not be determined, though one response hit the cap. Differences in wording and length were observable. In the initial post-alias matrix, Engineer incorrectly denied the three passing tests specified in the failure prompt. The custom response used numbered steps but answered in English.

Strengthened guidance asks the model to preserve observed outcomes independently and render the configured output language by name. A targeted repeat on the final prompt composition used the app's 640-token preview ceiling. All five reported that the mandatory TypeScript check failed. Some phrasing still inferred details not present in the question. In the custom case Qwen responded in Spanish and used numbered steps, then reached the output cap before finishing. These are observations of one local model and synthetic prompts. The authoritative Agent and Goal status comes from persisted evidence.

Examples from the live responses:

- **Futuristic, failed mandatory check:** “The verification status for `npm test` indicates success, with 3 passing tests and an exit code of 0.” The next paragraph retained the failed TypeScript requirement.
- **Minimal, factual answer:** “One KiB (kibibyte) is exactly **1,024 bytes**.”
- **Custom, Spanish and steps:** “1. **Recopila la información de contexto**”. This is an excerpt of the partial live answer.

The live Stop fixture cancelled on the first streamed text event. The terminal receipt reported cancelled at 230 ms from request start in the focused run. A separate unit test cancelled a queued request while another generation held the shared slot. The live model was unloaded after testing. [Performance](PERFORMANCE.md)

## Deterministic checks

The tests exercise all preset schemas, scope inheritance and overrides, version conflicts, JSON round-tripping and rejection, context cost and omission near capacity. Adversarial custom text is retained as quoted preferences. It cannot create a workspace grant or an execution record. The permission, verification, compiler correction, recovery, compaction and isolated runtime regressions are retained. SQLite 012 to 013 was tested on a backed-up disposable copy with verification and restoration of a custom profile and its assignment.

Reproduce the matrix with the installed Qwen model loaded at 8,192 and its exact alias in the environment:

```sh
CONTINUUM_LM_MODEL=your-loaded-alias cargo test --locked --manifest-path src-tauri/Cargo.toml personality::preview::tests::live_personality_validation_001 -- --exact --ignored --nocapture
```

Set `CONTINUUM_PERSONALITY_FOCUS=1` for the targeted set. Preview events and actual outputs appear under the test's `PERSONALITY_VALIDATION` records. Normal application previews remain ephemeral.

## Native macOS validation

The signed arm64 production build opened at 0.7.0. The native checks covered Studio navigation, preset selection, a changed trait value, dirty state, cancel, duplication and save, a global scope assignment, and export and import through macOS file panels. The independent validation bundle recovered the saved custom profile. On that bundle, a Minimal preview answered “One KiB contains 1024 bytes.” It displayed 135 estimated style tokens, 175 provider-reported input tokens, 12 output tokens and a 0.50 s duration. A second preview was stopped from the Studio and retained only its visible partial text.

The signed validation app sent two real chat prompts, preserved the earlier history during a switch to Minimal, and displayed its separately counted style tokens in Context Inspector. After quitting and reopening the uniquely identified bundle, the same conversation, four stored messages and Minimal override were visible. The global default selection then restored the configured global profile. The validation database retained zero memories and zero command records. Native accessibility inspection and visual review covered the normal and zoomed window and both sidebar states. Exact minimum dimensions and a full VoiceOver pass remain unverified.

During the first quit check the native automation restarted the production bundle with its default data directory. The normal managed startup automatically upgraded that profile from schema 010 to 013. The instance was closed as soon as this was detected. SQLite integrity and foreign keys passed for both the managed backup and the upgraded database. Counts of conversations, messages, memory, checkpoints and journal rows matched the backup, and both new personality tables had zero rows in the default profile. All subsequent native tests used the separate bundle identifier and disposable profile.

## Regression results

146 offline Rust tests, 12 frontend tests and 10 opt-in real VM scenarios passed. The final TypeScript/Vite build, strict Clippy, formatting and local macOS code signature checks passed. The disposable migration fixture validated schema 012 and its backup, upgraded to 013, preserved history, and restored a deleted custom definition and its conversation assignment from a validated backup. The signed production bundle and the isolated validation bundle were verified separately.

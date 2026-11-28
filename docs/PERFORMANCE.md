# Performance

Measurements use a Mac17,9 with Apple silicon and 24 GiB RAM, local providers and disposable workspaces. Rust test timings are from debug builds and are individual observations. The prior release was not benchmarked on the identical grouped workload.

- Qwen3.5 9B two-file calculator planning took about 7.9 seconds in one run.
- Two small diff previews took about 0.12 ms and coordinated publication including durable database and filesystem updates took about 73 ms.
- Opening the interrupted fixture database and reviewing the targets took about 158 ms.
- The synthetic 10,000-message context fixture reconstructed in about 49 ms cold and 37 ms with the cached path. Its data file was about 2.5 MB.
- Terminal throughput and guest resource use are unavailable because the command backend is disabled.

On the final source a successful grouped Qwen planning call took 6.77 seconds. A separate request took 15.52 seconds and omitted the required unittest implementation. Five repeated warm Chat requests took 113–147 ms each.

## Sandbox Engine

On Mac17,9 with 24 GiB RAM, a single one-file, in-memory snapshot with journal writes took about 0.33 ms in a Rust debug fixture. The standalone native probe took 0.12 s wall clock and about 9.5 MiB maximum RSS. The probe allocates no guest; launch, terminal, command, guest memory and cleanup performance are unmeasured.

## Alpine guest, macOS 27.0 arm64

On Mac17,9 with 24 GiB RAM and one guest vCPU/1024 MiB allocated, the measured fixture signaled VZ start in 0.078 s and stopped after 1.88 s, including guest boot, Python tests and shutdown. The complete developer batch took 9.93 s with `/usr/bin/time -lp` reporting peak resident size around 62 MiB. This covers the helper process, not total VM host consumption. Cancellation and timeout stop transitions took about 35 ms and 23 ms, respectively. The guest mounted an 8 MiB scratch tmpfs, and the final generated initramfs was approximately 15 MiB. Parallel download retries and duplicate generated artifacts brought staging to 953 MiB in this session. Guest memory use beyond configured and visible bounds, terminal latency and product-level cleanup remain unmeasured.

## Integrated runtime measurements

Single-run observations on Mac17,9, macOS 27.0, 24 GiB host RAM, locally signed offline Alpine 3.24.4 ARM64, 1 vCPU and 1 GiB assigned guest RAM. Qwen plan 7.62 s, coordinator guest calculator 2.59 s, initial eight-test fixture 2.37 s. Cancellation request to verified teardown 80 ms for a running synthetic test. The 5 s timeout run took 5.58 s end to end. Reopen to verified scratch cleanup took 392 ms. These are spot measurements with boot, staging and cleanup included in coordinator duration. Guest resident memory, per-stage overhead and output latency were not separately instrumented. Pinned inputs total 52,008,320 bytes before the overlay and helper.

## Runtime Expansion measurements

Spot measurements from the application coordinator on the 24 GiB Apple Silicon host. The guests used 1 vCPU, 1 GiB assigned RAM, and 8 MiB writable scratch. Values include asset verification, staging, VM boot, execution and teardown unless indicated otherwise.

| Phase | Observed |
| --- | --- |
| Workspace input review and snapshot preparation | About 0.6–1.2 ms on small fixtures |
| Python task-store suite, five tests | 2.52 s total |
| JavaScript utility suite, four tests | 3.02 s total |
| TypeScript suite, three tests | 3.22 s total |
| Strict TypeScript check | 4.62 s total |
| Cancellation through verified cleanup | About 55–176 ms |
| 5 s timeout through cleanup | About 5.58–6.44 s |
| Restart through verified scratch cleanup | About 2.83–2.97 s |
| New retained pinned layers | 32,715,551 bytes, shared by profiles |
| Total pinned kernel and runtime layers | 84,723,871 bytes |

The 18 authenticated Alpine APKs transferred 27,338,050 bytes. The pinned npm TypeScript tarball transferred 4,377,468 bytes. The temporary preparation tree measured 119 MiB. Distinct guest startup, first-output latency, report review overhead and host resident memory were not instrumented. The assigned memory is a VM allocation.

## Final validation · 0.3.2 Alpha

Spot measurements on the 24 GiB Apple Silicon Mac with local models. The disposable app opened and created its profile lock after 1.56 s. Native app RSS snapshots were about 115–133 MiB for the debug process. This does not include the WebView or virtualization processes.

Five short LM Studio Qwen requests delivered first usable text in 0.30–1.34 s. The serial integrated runtime fixtures produced visible output at 2.91 s (Python), 3.30 s (Node) and 3.15 s (TypeScript) from coordinator invocation, including boot and polling. Measured cancellation through verified cleanup took 99–120 ms. The 5 s execution deadline finished through cleanup in 5.61–6.07 s. Recovery through verified scratch cleanup took 2.96–3.02 s. Two sequential report previews took 0.31–1.21 ms in the test fixture. These guest measurements use 1 vCPU and 1 GiB assigned memory. Guest boot alone, input-to-frame delay and total VM resident memory were not instrumented.

## Continuity Engine · 0.4.0 Alpha

Measurements use macOS arm64, LM Studio Qwen3.5 9B, and the original 8,192-token cap. The before-and-after inputs share the objective, utility, and target path. Workspace size, prompt revisions and provider warm state differ. Treat these as outcome measurements and avoid inferring a speedup.

| Measure | Genesis 001 baseline | 0.4.0 regression |
| --- | --- | --- |
| Agent outcome | No proposals in three runs | Native and automated runs reached review with the original path |
| Plan duration | 6, 5, 14 seconds across failed runs | 9.198 s native and 16.471 s in an automated context/path run |
| Context assembly and source retrieval | Unrecorded | Native 4 ms total, including 3 ms retrieval. Automated 8 ms including 7 ms retrieval |
| Estimated request input | Unrecorded for planner. 505 displayed for separate conversation | 3,458 native and 3,829 automated |
| Provider-reported plan tokens | Unrecorded | 1,199 input and 326 output native. 1,426 input and 644 output automated |
| Corrections | Two manually supervised corrections | Zero in those context/path runs. Another automated run recovered one schema error automatically. The command-completeness regression is reported separately |
| Host app RSS | 245,472 KiB in the Genesis debug profile after restart | 144,736 KiB in one sample after the 0.4.0 native review. Not a controlled comparison |

The request reserves 2,048 output tokens and 256 tokens of safety margin. The planner's estimates are conservative in these samples. Restart recovery was verified without a dedicated latency measurement. No separate Memory Core timing was captured. The eight real-VM regressions finished in 100.20 s serially. In those fixtures, TypeScript cancellation through verified cleanup took about 99 ms.

The final live fixture, including exact command validation, reached review in 16.719 s without a correction. Context assembly took 6 ms, including 5 ms for retrieval. The structured request estimated 3,941 input tokens and LM Studio reported 1,451 input and 660 output. A prior run showed the value of the new command check: after one schema correction, the model omitted the command and the entire plan was rejected.

## 0.4.2 Alpha · AutoCompact

The Chat regression used an 8,192-token window, 2,048 reserved output tokens, and 72 synthetic history messages on the Apple M5 Pro development Mac with 24 GB of unified memory. No provider was called for this test. The history estimate covers text retained across turns, and the admitted input covers one request.

| Cycle | Cumulative history estimate | Candidate input estimate | Admitted input estimate | Local reconstruction |
| --- | ---: | ---: | ---: | ---: |
| 1 | 12,831 | 12,839 | 4,788 | 5.33 ms |
| 2 | 26,165 | 26,173 | 4,788 | 4.50 ms |
| 3 | 39,499 | 39,507 | 4,788 | 5.04 ms |

A separate LM Studio smoke test used Qwen3.5 9B with an 8,192-token configuration and a synthetic history estimated at 44,054 tokens. AutoCompact admitted 892 conversation tokens. The accepted plan used 3,774 estimated total input tokens. LM Studio reported 1,415 input and 566 output tokens. Planning took 13.338 s. A repeat on the final code also accepted the plan in 11.664 s, with the same input counts and 390 reported output tokens. Provider usage describes the reported request, while the estimate includes the input assembled by Continuum. No multi-turn provider consumption, peak memory, or live 16K comparison was measured for this milestone.

## 0.4.3 Alpha · Verification Engine

The Genesis 004 verification regression used the pinned Alpine ARM64 TypeScript guest, 1,024 MiB assigned guest memory and an Apple M5 Pro host with 24 GB of unified memory. Each measurement includes guest boot, isolation verification, the command and shutdown. There was no model call for this deterministic regression.

| Fixture | Strict TypeScript | Node TAP | Report reconstruction | Compact evidence references |
| --- | --- | --- | --- | --- |
| Non-exported type and invalid argument | Exit 2 · 3.770 s | 1 pass · 3.267 s | 1.158 ms | 1,484 bytes |
| Corrected equivalent | Exit 0 · 4.051 s | 1 pass · 3.255 s | 0.738 ms | 1,101 bytes |

The reconstruction times measure the local report computation before serializing it for display. The byte count is compact snapshot metadata rather than model token usage. The correction prompt admits at most four unique diagnostic lines and allocates at most 520 estimated tokens for this category. The targeted regression measured 385 estimated tokens for the correction context. Command output remains in bounded runtime records. The host and guest memory peaks were not measured independently.

## 0.4.4 Alpha · Precision Editing

Genesis 006 charged 361 estimated declaration tokens per planning attempt on the 8,192-token configuration. Planning took 109.724 s across four iterations. Actual provider counts appear in the experiment report. Its two failed managed guest checks took 3.534 s (strict TypeScript) and 2.497 s (Node). There is no successful task-completion time for this experiment.

In the separate controlled VM regression, the faulty fixture passed one Node test in 3.234 s and failed strict TypeScript in 4.020 s. Two exact structured replacements produced a reviewed diff. After approval, one Node test passed in 3.282 s and strict TypeScript passed in 4.014 s. Evidence reconstruction took 1.036–1.038 ms. The diagnostic correction context used 423 estimated tokens. The nine real VM scenarios took 119.14 s in this run.

## 0.4.5 · Adaptive Correction

On the local Apple Silicon host, the repeated offline Genesis 004 fixture took 16.79 s. The failing candidate passed its one runtime case in 3.388 s and failed strict TypeScript in 3.862 s. The corrected controlled candidate passed its one runtime case in 3.227 s and strict checking in 3.961 s. Reconstructing the failing evidence took 1.820 ms for 1,484 snapshot-reference bytes; the passing evidence took 0.816 ms for 1,101 bytes. The test reported 423 estimated verification-context tokens. This is one workload and one estimator, not a provider-reported charge or a benchmark of all source retrieval. Nine real VM regression scenarios passed in 118.77 s in the development build and in 120.39 s on repetition. The final nested-edit schema change was covered by the Rust suite. The complete offline Rust suite at delivery took 2.89 s excluding compilation and opt-in scenarios. See the separate Genesis 007 report for model planning, experimental command durations and mutation results.

## Focused validation · Genesis 008

A recorded 57.604 s of planning across nine provider requests. B recorded 68.112 s across seven. A used 2,048 tokens of initial output reserve and 3,072 for corrections within the same 8,192-token model context. The declaration observation cost 214 estimated tokens per native attempt. One controlled verification regression reconstructed failed evidence in 1.107 ms; passing evidence took 0.797 ms. The ten offline VM scenarios completed in 131.37 s. The separate archived-test mutation replay discovered five tests per variant in 11.10 s overall. Individual run times, usage and limitations are in docs/genesis/EXPERIMENT_008.md.


## 0.5.0 · Tool Intelligence Validation 001

Apple Silicon macOS, separate native profile, Qwen3.5 9B, LM Studio, 8,192-token context. The bundled reference discovered 3 tools in 4 ms. Natural-language reference selection took 127 µs and explicit selection took 55 µs. Both reference invocations finished below the inspector's 1 ms resolution. These are single observations, not startup or remote network benchmarks.

The selector reads compact metadata. The inspector estimated 21 tokens for the read schema and 46 for the mutation schema. Both schemas and response bodies stayed outside the model inputs. Local prompt estimates were 65 and 229 tokens for the respective Chat turns. LM Studio reported input/output totals of 28/39 and 98/459 tokens. Those counts describe the conversation turns, including their accumulated history. They are not tool overhead measurements.

The existing regression VM suite completed 10 scenarios in 126.30 s. The macOS release bundle measured approximately 31 MiB. Incremental startup, registry resident memory, HTTP latency percentiles, and reconstruction time were not isolated in this run.

## 0.5.1 · Tool Intelligence Validation 002

Apple Silicon macOS, debug Rust test, 60 paired ambiguous/specific probes for each synthetic catalog. The measurements cover local catalog ranking from already-loaded descriptors. They exclude discovery, network, schema parsing and model inference.

| Catalog size | Median | p95 |
| ---: | ---: | ---: |
| 10 | 11 µs | 14 µs |
| 50 | 36 µs | 39 µs |
| 100 | 68 µs | 106 µs |
| 500 | 363 µs | 461 µs |

The ranking pass added zero schemas to the model prompt. The live backend plan with Qwen3.5 9B and 8,192 tokens took 6.44 s. This includes model inference and planning validation. The final signed-binary stdio smoke runs took 291.90, 8.33 and 8.44 ms, including subprocess startup and JSON-RPC exchange. The operating-system Keychain round-trip fixture took about 50 ms. Native Plugin Manager startup, authenticated network latency, and memory overhead were not isolated. These fixtures differ from Validation 001 and do not establish a before/after speedup.

## 0.6.0 · Advanced Intelligence Validation 001

Apple M5 Pro with 24 GiB physical memory. Qwen3.5 9B through LM Studio, one active application request at a time and an effective context of 8,192 tokens. The fixture reused one loaded runtime across four roles. These figures measure a read-only goal with no guest execution.

| Role | Estimated input | Provider input / output | Inference |
| --- | ---: | ---: | ---: |
| Architect | 810 | 318 / 175 | 4,798 ms |
| Developer | 1,232 | 475 / 123 | 2,677 ms |
| Tester | 1,496 | 631 / 195 | 4,069 ms |
| Reviewer | 1,992 | 855 / 164 | 3,678 ms |

The completed goal took 15,281 ms including SQLite checkpoints and review. The budget charged 10,330 tokens across four requests, including the 1,200-token output reservation per role. LM Studio reported 2,279 input and 657 output tokens in total. Queue time rounded to zero in this uncontended run. Pressure was normal and OS swap in use was 996,933,632 bytes in the recorded admission samples. This is a host reading. Model RSS, profile-specific additional allocation and independent routing percentiles were unavailable. Earlier single-plan measurements had different workloads and do not establish a speed comparison.

## 0.6.1 · Genesis Benchmark

Matched A/B used an Apple M5 Pro with 15 CPU cores and 24 GiB unified memory. LM Studio CLI commit `43d4b26` selected the MLX Apple Metal NAX runtime `1.15.2`. The local Qwen3.5 9B 4-bit affine safetensors variant is 5.98 GB on disk. Weight shard SHA-256 values were `973cc1efdedb4d327993fb9c27865f0bcfd9015897d5f0ca9ffb6cda6a0768e5` and `597dae0ed72b60acc07382e8ea0cdb9509c54128e07b0eaa9cf4996373d5ca7d`. Context was 8,192 with a single parallel slot.

The matched panel took 232.621 active cell seconds across 49 model requests. Review pauses and verifier scheduling between worker passes are excluded. The app-hosted guest used a one-vCPU 1,024 MiB policy with 64 KiB output and a 45 s ceiling. Actual peak model RSS and guest peak usage were unavailable. Observed host swap was 955–963 MB decimal during matched phases. The OS pressure guard stopped dispatch at warning and resumed under normal pressure. [Matched results](SURGICAL_EDIT_COMPARISON.md)

A separate Qwen read-only four-role test took 13.008 s, with 5,277 estimated input, 2,045 reported input and 563 reported output tokens. Context assembly took 1.997, 0.644, 0.796 and 0.943 ms in role order. Queue time was under the 1 ms recording resolution for all four. Four verified role receipts survived closing and reopening SQLite with no replay. This run exercised handoff construction and inference, with no file modifications.

## 0.6.2 · Adaptive Model Intelligence

The sealed matched repeat recorded 208.213 active cell seconds across 50 Qwen requests. Both arms observed 954,990,592 bytes in swap at their inference sampling points. The desktop has 24 GiB unified memory. One resource pause required releasing and reloading the benchmark-owned model. The final cold load reported 4.98 s and displayed 5.57 GiB for Qwen. Peak unified allocations and per-cache usage were unavailable. The review pauses and guest-only qualification time are outside the active-cell totals. [Matched repeat](SURGICAL_EDIT_COMPARISON.md)

The read-only four-role regression completed in 12.990 s with 2,043 provider input tokens, 560 output tokens and four identical restored receipts. Context assembly by role measured 0.513, 0.666, 0.670 and 0.502 ms. First visible content measured 1,354, 419, 548 and 642 ms. These timings include local provider handling and are distinct from the internal first-token clock.

SmolLM2 routed 20 controlled cases in 1.939 s, including cold start. The median first visible content was 7.5 ms, and the first request took 666 ms to visible content. It reported 1,891 input and 320 output tokens. The exact score was 4/20, while fixed deterministic rules matched all 20 designed labels. Tokens per second were not inferred from these short constrained samples.

Five held-out qualification cases and two historical error reproductions ran in the pinned guest in 134.51 s. Each new case used independently approved controls, with separate fresh positive workspaces and a semantically incorrect negative. The regular guest regression suite ran ten scenarios in 127.74 s.

## Genesis 009 final development comparison

Apple M5 Pro, 24 GiB unified memory, LM Studio at 8,192 context tokens and a single loaded inference model and slot. The offline Alpine guest was assigned 1 GiB and one vCPU. Measurements exclude downloading, manual review and other pauses. Some older Qwen observations included a fresh compiler diagnostic guest. The new runs use the matching independently reproduced diagnostic receipt. Load comparisons span different cache conditions.

| Measurement | Qwen3.5 9B MLX | Qwen2.5-Coder 7B GGUF |
| --- | ---: | ---: |
| Requested generations | 82 | 66 |
| Locally estimated input tokens | 60,669 | 48,105 |
| Provider-reported input / output | 18,924 / 4,141 | 14,695 / 2,983 |
| Median first visible content | 270.5 ms (38 samples) | 241.0 ms (66 samples) |
| Provider output per generation second | 42.7 tokens/s | 46.4 tokens/s |
| Summed model request time | 96.959 s | 64.330 s |
| Summed guest verification time | 312.502 s | 382.946 s |
| Total active cell time | 479.206 s | 447.330 s |
| Initial observed model load | 6.19 s | 5.35 s |
| LM Studio displayed loaded size | 5.57 GiB | 4.36 GiB |
| Host swap used at inference samples | 886.75–918.75 MiB | 862.75 MiB |

The reported throughput divides output tokens by the full measured request duration and includes prefill and provider overhead. First visible content covers a Qwen subset because the older runs omitted that timestamp. All included inference admission samples reported normal pressure. Coder's later reloads reported 772–1,040 ms. The displayed loaded sizes, assigned VM memory and host swap are different measures. Peak unified memory and effective KV-cache allocations were unavailable. All eligible requests reported `stop` and zero reasoning tokens. Some returned syntactically incomplete source despite `stop`. [Performance JSON](benchmarks/genesis-009-final-performance.json)

## 0.7.0 Personality Validation 001

At 8,192 effective tokens, the five built-in preview styles used 103–145 estimated style tokens. The final focused custom Spanish profile used 226. These are local estimates of the style block. The complete provider reports include the full system/user input.

The 36-request post-alias matrix completed 21 previews and streamed partial text in 15 limit cases. Completed requests took 0.97–4.35 s with a 2.46 s median. LM Studio reported 139–180 input and 45–231 output tokens on those 21 requests. The six-request targeted repeat with the app's 640-token ceiling completed all five failure cases. The sixth, custom profile case emitted Spanish numbered output and reached its cap. Prompt construction in the targeted repeat took 53–162 µs with a 108 µs median. The 13-turn disposable reconstruction fixture ran 50 warm samples with a 181 µs median and 196 µs p95. This is absolute reconstruction time. No matching pre-0.7.0 timing control was collected. [Raw evidence](benchmarks/personality-validation-001.json)

## 0.8.0 Voice Validation 001

The signed worker generated Spanish and English PCM at 22,050 Hz. The packaged process took 0.70 s for 1.74 s of English audio and 0.47 s for 2.46 s of Spanish audio. Maximum RSS was 45.3 and 45.7 MiB. Peak footprint reported by the OS was approximately 10.3 MiB for both runs. Occupied swap stayed at 838.75 MiB. Measurements cover the helper subprocess and exclude other macOS speech services. Recognition latency, word error rate, first model token, audible latency and combined resource use remain unmeasured. [Conditions and fixtures](VOICE_VALIDATION_001.md)

## 0.8.1 Voice and Memory

CPU-only Whisper generated synthetic fixture transcripts in 672–684 ms with 325.8–326.5 MiB maximum subprocess RSS. The English synthetic audio → real local Chat → speech PCM chain finished in 1,509 ms after the fixture was prepared. Whisper took 712 ms and Chat produced first visible content in 121 ms. These are not native microphone or audible latency measurements. [Voice fixtures](VOICE_VALIDATION_001.md)

The 50-turn Memory Validation 002 session used a 3,072-token app window and produced 28 automatic compactions. Median first visible content was 455 ms. LM Studio reported 39,647 input and 150 output tokens across the main session. The app estimated 101,201 input tokens. These are cumulative per-request totals and differ from the active context limit. Occupied host swap ranged from 838.75 to 1,418.75 MiB across spot checks during combined validation and compilation. The change cannot be attributed to the memory workload. Peak LM Studio RSS was not isolated. [Conditions](MEMORY_VALIDATION_002.md)

## 0.8.2 Lexicon

The ASCII renderer computes one fixed 60 × 22 frame at most every 50 ms. The pure frame generator measured 0.038–0.062 ms median per frame across four modes and 500 warm samples on this Apple Silicon host. The measured p95 range was 0.054–0.101 ms. An independent Node batch yielded medians of 0.040–0.063 ms. These measurements exclude DOM updates, rendering and GPU energy. The front end avoids duplicate frame writes and pauses offscreen, hidden or unfocused. System reduced motion disables animation. [Conditions](LEXICON_ENGINE.md) · [Native audit](NATIVE_RELIABILITY_082.md)


## Native stability · 0.8.3 Alpha

On the 24 GiB Apple Silicon Mac, macOS reported Warning (native level 2) throughout sampled work. Used swap ranged from approximately 2,215 to 2,311 MiB. LM Studio reported an existing idle Qwen2.5-Coder instance at 4.68 GB and gave a low-confidence 7.79 GiB load estimate for Qwen3.5 9B at 4,096 tokens. The model was not loaded for this pass. These observations establish the active resource guard and do not identify the root cause of system-wide pressure.

The signed disposable process appeared about 141 ms after starting the guarded launcher, including its preflight. This is process discovery rather than WebView readiness. One eight-second idle sample used 0.14 CPU seconds (about 1.7% of a single core), with parent-process resident memory from 98.7 to 96.1 MiB. WebKit, GPU and a native animation-only comparison were not measured. Source inspection showed that the previous Terminal scheduled 2.5 history requests per second even when idle or closed. The current implementation refreshes on lifecycle events and polls only during active visible streaming.

The direct signed English helper probe under a network-deny rule took 0.88 s and reached 45.8 MiB maximum RSS. The bilingual signed integration emitted 38,410 and 54,202 frames at 22,050 Hz. The offline recognizer processed 2,566 ms of synthesized English in 715 ms (1/8 word errors) and 3,317 ms of Spanish in 665 ms (2/11). Cancellation took 27 and 28 ms including the harness's initial 25 ms delay. These are synthetic observations. The native microphone and preview were blocked by current resource admission.

## Setup Wizard & User Experience · 0.9.0 Alpha

On the 24 GiB Apple Silicon Mac at normal memory pressure, the signed disposable validation process appeared approximately 106 ms after the guarded launcher started. That interval ends at process discovery and excludes the time until the WebView becomes interactive. One 8.04-second idle sample in the settings view recorded 135.6–135.7 MiB application-process RSS and no CPU-time increment at the 10 ms resolution reported by macOS. WebKit helper memory, GPU load and screen reader performance were outside those measurements. No language model was loaded for this measurement.

Separate lazy chunks keep Setup Wizard and System Health off the Chat startup path. The initial production JavaScript bundle measured approximately 431 kB uncompressed and 128 kB gzip. The observed disposable offline calculator fixture took approximately 2.51 seconds from approved command dispatch through verified guest cleanup and returned eight passing Python tests.

## Security, Compatibility & Final Validation · 0.9.1 Alpha

Measurements use a 24 GiB Apple Silicon Mac running macOS 27.0. The two provider sessions ran serially and used installed weights. Agent planning and Chat generated only disposable fixture text.

| Workload | Observed result |
| --- | --- |
| LM Studio, Qwen3.5 9B, 8,192 tokens, one slot | 6.22 s command load including overhead and 0.68 s unload. LM Studio reported 5.57 GiB at load. The prior 7.79 GiB estimate was low confidence. |
| LM Studio Chat | First visible output 473 ms and total 497 ms for one response. The local cancelled record settled in 1.50 ms from its first-text cancellation callback. The full harness took 75.39 s including a missing model case and restart evidence. |
| Agent planning with Qwen3.5 9B | A verified plan reached review in one attempt. 15.91 s planning, 8 ms source retrieval, 9 ms context assembly, 4,247 estimated input tokens and 1,676 provider-reported input tokens. |
| Local-only Ollama, SmolLM2 135M | First visible output 297 ms and total 308 ms. Local cancellation record settled in 0.49 ms. The daemon reported 381,828,463 resident bytes and 4,096 context for the final sample, with owned unload observed in 5 ms. |
| Ollama OpenAI-compatible route | First visible output 298 ms and total 2.06 s in one run. The provider supplied no input-token count for this route. |
| AutoCompact | Three windows each returned 4,712 active estimated tokens with 2,048 reserved. Across 39,499 cumulative history tokens, the individual compactions took 3.66, 2.45 and 3.28 ms. |
| Long history, 10,000 synthetic messages | Reconstructed in 50.26 ms cold and 37.54 ms cached. Memory retrieval 1.79 ms, backup 97.58 ms and reopen 22.94 ms. |

Estimates for model memory and local cancellation are not direct measures of system RAM or the provider's final teardown. The dedicated unload commands demonstrate when the test model was absent from the provider's inventory. Native physical input, WebKit/GPU attribution and public-installation performance remain unmeasured.

The signed final validation process appeared 101 ms after the launcher began. This measures process discovery. In the rebuilt bundle, the main process held 130.5 MiB RSS at both endpoints of one 6.01 s idle sample and accumulated 0.13 s of CPU time. The window had a fictional conversation open, with no inference, VM or audio running. The sample excludes WebKit subprocesses and GPU use. The offline VM calculator took 2.50 s including execution and verified cleanup. Python, Node and TypeScript cancellation-to-cleanup samples ranged from about 135 to 195 ms. Parent-crash restart-to-cleanup took 2.63–2.66 s. The synthetic Whisper tests processed 2.566 s of English in 3.985 s and 3.317 s of Spanish in 0.651 s. These are two observations with different warm states and speech fixtures.

## Release Blocker Closure · 0.9.2 Alpha

On the same Mac, LM Studio loaded Qwen3.5 9B at 8,192 tokens in 5.69 s and reported a 5.57 GiB load. The model was unloaded before guest admission. The native one-test Python smoke run took 2,347 ms including VM cleanup. Ten separate guest regression scenarios ran serially in 125.17 s. The validation operator workflow was prepared with macOS pressure level 1. These are measurements of separate workloads. No new physical audio latency or per-process recording resource measurements were made. [Validation](RELEASE_BLOCKER_VALIDATION.md)

## Final Validation & Release Preparation · 0.9.3 Alpha

- Qwen3.5 9B at 8,192 loaded in 5.50 s. LM Studio reported 5.57 GiB. The measured Chat fixture streamed its first visible text at 721 ms and finished in 745 ms. Ollama and its compatible route showed initial text in 287 and 299 ms and reached the output limit after 5.65 and 5.59 s. Their incomplete status remained visible.
- The exact-output guest controls took 2.462 and 2.477 s including verified cleanup. The existing ten scenarios and the initial assertion-failure control ran in 126.92 s. The targeted two-run fixture then passed in 5.68 s.
- Synthetic English and Spanish recognition took 711 and 657 ms for 2.566 and 3.317 s input. The separate synthetic voice-to-Chat test reached first text in 374 ms and generated 24,842 local PCM frames at 22.05 kHz. Physical microphone latency and audible playback were not measured.

## 0.9.5 Chat output budget follow-up

LM Studio loaded the installed Qwen3.5 9B model with an effective 8,192-token window, a temporary model identifier and one inference slot. Load time was 5.46 s and the provider reported 5.57 GiB. That number is a provider report. macOS pressure stayed at level 1 at the admission checks. The temporary model was unloaded after testing.

Four requests to the local OpenAI-compatible endpoint asked for exactly `OK` with reasoning explicitly disabled and temperature zero. Each completed and returned the expected text. The 2,048-token trials took 157 ms and 114 ms to first text. The 4,096-token trials took 114 ms and 115 ms. Each reported 21 prompt tokens, two completion tokens and zero reasoning tokens. These single-prompt samples show that both output limits fit the fixture. They cannot establish a latency improvement or support a change to the default.

A second matched endpoint control asked for exactly `Cedar compass.`. It varied the output limit and whether the reasoning setting was sent. [LM Studio Chat Completions](https://lmstudio.ai/docs/developer/openai-compat)

| Output limit | Reasoning setting | First text | Total | Provider tokens | Outcome |
| --- | --- | --- | --- | --- | --- |
| 64 | Omitted | None | 1,232 ms | 22 prompt, 64 completion, 64 reasoning | Output limit, no visible reply |
| 64 | Explicitly off | 129 ms | 164 ms | 24 prompt, 5 completion, 0 reasoning | Exact reply |
| 2,048 | Omitted | 21,127 ms | 21,163 ms | 22 prompt, 1,197 completion, 1,190 reasoning | Exact reply after trimming whitespace |
| 2,048 | Explicitly off | 131 ms | 166 ms | 24 prompt, 5 completion, 0 reasoning | Exact reply |

The 64-token case is a reproducible mechanism for the observed symptom. The original 0.9.3 request did not retain usage, so its cause remains unconfirmed. Chat displays reasoning-specific guidance only when the provider sends a reasoning frame or reports reasoning tokens. The generic compatible adapter continues to omit provider-specific controls. Select the dedicated LM Studio adapter to use reasoning controls advertised by its model registry.

The updated Continuum backend fixture sent five requests in one disposable conversation through the LM Studio adapter. All five returned exactly `OK` after trimming whitespace. They alternated the normal 2,048-token and explicitly configured 4,096-token output limits. First visible text took 126–397 ms. LM Studio reported 186–286 input tokens as the conversation grew and two output tokens on each request. The fixture itself ran in 1.29 s.

## 0.9.5 Native startup and idle baseline

Source `30749e3`. The optimized arm64 validation bundle was ad hoc signed and used a new dedicated application identifier and database. The host was an Apple M5 Pro with 24 GiB of unified memory on macOS 27.0 (`26A428`). The first run used a fresh profile. Two relaunches reused it. No model request, VM, microphone or Telegram listener was started.

The probe started each trial with `NSWorkspace.openApplication`, with app activation disabled. It polled the Core Graphics window list every 20 ms for the first standard-sized, on-screen window owned by the launched PID. That endpoint measures window availability. WebView interaction and provider readiness were outside the check. After three seconds of settling, `proc_pid_rusage` sampled the app process at the beginning and end of an eight-second idle interval. The final column measures time from the normal quit request until macOS reported process termination. [Apple window metadata](https://developer.apple.com/documentation/coregraphics/cgwindowlistcopywindowinfo(_:_:))

| Trial | Launch callback | First window | Process RSS | Physical footprint | Idle CPU time | Quit |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Fresh profile | 400 ms | 629 ms | 120.3 → 114.4 MiB | 35.8 → 34.5 MiB | 4.26 ms | 59 ms |
| Relaunch 1 | 84 ms | 278 ms | 116.1 → 110.1 MiB | 33.4 → 32.1 MiB | 4.21 ms | 30 ms |
| Relaunch 2 | 79 ms | 263 ms | 116.0 → 110.1 MiB | 33.3 → 32.1 MiB | 4.00 ms | 58 ms |

Idle CPU averaged approximately 0.05% of one core in each sample. RSS and physical footprint are distinct macOS measurements. Both exclude separate WebKit and GPU processes. This background-launch workload differs from the prior foreground Chat and settings measurements. The three trials establish a reference on this host. The disposable database reported schema 015, a successful integrity check, no foreign-key violations, zero conversations and zero operation journal entries after the last quit. No validation process remained.

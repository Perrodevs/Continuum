# Genesis 007 · Adaptive Intelligence

## Conditions and authorship

The disposable clone on experiment/genesis-007 started at 33e766c294e380554b84f5fab2f52764ccc42138. The native app ran in a dedicated 0.4.5 development profile. It used LM Studio, Qwen3.5 9B 4-bit MLX and 8,192 tokens, with 2,048 tokens reserved for output. The supervisor supplied the same minimal Node type declaration fixture as Genesis 006 and the two supported command requirements. Qwen received no test implementation or expected answers. Continuum retrieved production source, generated the plan and file, created a checkpoint and applied the individually reviewed file. The supervisor selected the three exact snapshot inputs and separately approved the compiler and TAP commands in the UI. Neither the original repository nor the generated test was edited by hand.

## First candidate

The initial plan reached review in 26.954 s, with two provider requests. The assembled input estimate was 5,050 tokens; LM Studio reported 2,011 input and 1,123 output tokens on the structured response. Qwen imported the real public terminalLabel using the correct relative path with its .ts extension. It used valid active-state names and included assertions about availability. It omitted the requested reference to the ambient Node declaration fixture. The deterministic preflight checked the imports present in the file and did not detect the missing directive. The file contained five discovered tests despite its plan claiming exactly three.

The generated file SHA-256 was 9347dc7cf756d32e126ae77b0db8fd0459d8f621f4e44a941c60a5affa7d332d.

| Approved guest command | Result | Duration | Execution record |
| --- | --- | ---: | --- |
| Strict tsc on the generated file | Exit 2, TS2307 at 1:18 and 2:34 for node:test and node:assert | 3.333 s | 1b098dba-8cd6-406f-81eb-0b481845c079 |
| Node TAP on the same file | Exit 0, five discovered and five passed | 2.124 s | 796a801b-0878-43f8-a35b-91f146d03d2f |

Both runs used an offline disposable guest with one vCPU and 1,024 MiB allocated memory and recorded verified cleanup. The minimum of three passing tests is a runtime floor. It does not establish the exact count or prove ordering coverage.

## Independent review

In a separate disposable copy, the supervisor reran the exact generated test hash under host Node 26.13.0 with its permission model enabled, no child processes or network grant and filesystem reads restricted to the copy. This independent mutation check supplements the application-managed guest runs. The control passed 5/5. A wrong fallback string caused three failures (exit 1). Reversing the order used to pick the first active state passed all five (exit 0). No assertion compared two competing active states. No independent sign-off was granted.

## Comparable earlier experiments

| Native trial | First candidate | Strict / TAP of applied candidate | Behavior |
| --- | --- | --- | --- |
| 005 | Reached review in 32.953 s | 2 / 1 | Zero passing tests, invalid Node import and Deno global; two later invalid unified patches |
| 006 | Rejected; applied candidate at iteration 4 | 2 / 1 | Zero behavioral tests; incorrect reference and bare module path; no iteration available after verification |
| 007 | Reached review in 26.954 s | 2 / 0 | Five runtime passes; valid production import, absent declaration reference and undetected ordering mutation |

The model and context size were comparable; the instruction wording, orchestration and generated content differed. A single trial cannot isolate their causal effects.

## Corrections and closure

**Experiment outcome: FAILED.** The application withheld full verification. No correction passed proposal validation or reached the approval queue. The model's original file and the historical Genesis 005/006 evidence were preserved.

| Run / dispatch | Charged allowance | Planning time | Estimated input | Reported input / output | Result |
| --- | --- | ---: | ---: | --- | --- |
| 1 / 1 | Initial | 26.954 s | 5,050 | 2,011 / 1,123 | Accepted |
| 2 / 1 | Diagnostic | 43.536 s | 5,438 | unavailable | Output limit |
| 2 / 2 | Planning reformulation | 40.977 s | 5,526 | unavailable | Output limit |
| 3 / 1 | Diagnostic | 44.704 s | 5,380 | unavailable | Output limit |
| 3 / 2 | Planning reformulation | 31.554 s | 5,468 | 1,734 / 1,487 | Attempted creation on existing target |
| 4 / 1 | Diagnostic | 24.934 s | 5,454 | 1,709 / 1,084 | Attempted creation on existing target |

The three diagnostic iterations and two planning reformulations exhausted the corresponding allowances. The supervisor supplied bounded feedback about the observed diagnostics and the surviving order mutation on the last iteration. Ten provider requests included inspection and generation. The six recorded planning attempts totaled 212.659 s, including 185.705 s after initial review. Creation of the first run to the last failure took about 328 s, including two isolated commands and supervised reviews. Correction prompts allocated 428 estimated tokens to verification and 361 to declarations. Neither host peak memory nor reasoning-token counts were measured.

After quitting and relaunching the disposable native app, Agent reopened at iteration 4/6 with the terminal error. All six attempt rows, the four prior checkpoint IDs and both original VM execution IDs remained. A fifth checkpoint marked clean shutdown. No commands replayed. Schema version 10 reported integrity OK and no foreign-key violations.

Two orchestration defects were identified using this trial. The nested precision-edit schema still offered file creation during correction of an existing file, although the write validator correctly rejected it. The final-attempt classifier mislabeled a provider output-length stop as an infrastructure failure. Both were corrected and regression tested in the delivery branch. The newer configurable policy, additional hash-bound excerpt context and final fixes were not present in the native experiment bundle. The trial was not restarted to obtain a more favorable result. Its evidence does not establish that those fixes make Qwen pass. Next comparison: keep task, output reserve and acceptance checks fixed; measure the fraction of valid, minimally targeted edits before evaluating a coding-specialized model.

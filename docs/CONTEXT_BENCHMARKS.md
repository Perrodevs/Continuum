# Context benchmark · Genesis 002

Apple Silicon, 24 GiB unified memory. Continuum 0.4.0 Alpha, commit d94f817. LM Studio reported Qwen3.5 9B in 4-bit quantization and a maximum context of 262,144. Each measured load used one parallel slot. A disposable copy of the Genesis planning fixture kept the objective, source, workspace noise, model and default sampling behavior fixed. The loaded and effective contexts were verified for every run. One stochastic run per size is a comparison of observations, not a success-rate estimate. The benchmark stopped at proposal review.

| Loaded and effective context | Plan, file and exact Node TAP command | Corrections | Total | Estimated / reported input and reported output |
| ---: | --- | ---: | ---: | --- |
| 8,192 | Rejected twice by the structured parser | 1 | 24.18 s | 3,941 / 1,451 in, 528 out → 4,069 / 1,485 in, 425 out |
| 16,384 | Both proposals accepted and persisted | 0 | 13.73 s | 3,941 / 1,451 in, 475 out |
| 32,768 | Rejected twice by the structured parser | 1 | 29.56 s | 3,941 / 1,451 in, 780 out → 4,069 / 1,485 in, 501 out |
| 65,536 | Both proposals accepted and persisted | 0 | 15.22 s | 3,941 / 1,451 in, 553 out |

The input cap was the effective context minus 2,048 reserved output tokens and 256 of safety margin. The first structured call used the same source excerpts and input count at each size. The fresh fixture had no conversation history or retrieved memories. Estimated categories for that call were system 260, objective and exact command requirement 368, schema 1,115, workspace metadata 522, source 1,278 and formatting 398. Native inspection was a separate request, with tool schemas and a 384-token output cap. Duplicate reads were omitted. No length-limit signal was observed. Raw latency to first token and separate reasoning-token counts were not recorded.

Continuum's fallback counts roughly one token per two ASCII letters, digits or spaces and charges punctuation and other characters by UTF-8 width. That estimate is conservative for code and serialized schemas. LM Studio counts the rendered prompt with the model tokenizer, including its own template. At the first structured call the local estimate was 2.72× the reported input. The difference is real for this workload. There was still ample headroom at 8K, and the same reported input produced both valid and invalid plans. The data does not establish insufficient context as the cause of those invalid responses. The earlier 0.4.0 regression also reached review at 8K.

LM Studio listed 5.98 GB at all four sizes and its load message reported 5.57 GiB. These are model-load estimates, not peak process measurements. System free-memory percentage was 43–46% during the measured points and swap remained 2,039.88 MiB. The model was restored to the original 8,192 context, four parallel slots and one-hour TTL after testing.

Recommend 8,192 as the default for this class of scoped task and 16,384 for the supervised run. Grow the manual cap when diagnostics show missing relevant evidence. The existing manual limit, provider-detected limit and output reserve controls stay in effect. No adaptive admission heuristic was added. A single ratio on a short fixture is insufficient to safely replace conservative accounting. A follow-up should measure exact model-tokenizer counts and saturation on larger projects before changing allocation.

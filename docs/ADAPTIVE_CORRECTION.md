# Adaptive Correction Engine

Before a model request, the Rust coordinator reads the persisted attempt chain for the current task. It charges native inspection and structured generation separately. A retry records its class on the existing planning attempt before contacting the provider. Subsequent updates preserve the class. AutoCompact stores the aggregate counts alongside verification and proposal references. Restart reads the original rows. SQLite schema 010 remains sufficient.

| Allowance | Default |
| --- | ---: |
| Initial plan | 1 |
| Planning reformulations | 2 |
| Schema repairs | 2 |
| Substantive corrections, preflight plus diagnostic | 3 |
| Substantive slots accessible before failed verification | 2 |
| Provider inspection and generation requests | 16, including 2 reserved for the verification phase |
| Planning iterations | 6 |
| Automatic retries per iteration | Adjustable through the existing Agent controls |

The global request ceiling and per-stage ceilings apply together. An individual iteration can stop earlier due to timeout, repeated identical output, a workspace change, cancellation, or an unsupported model. Separately recorded cancelled and infrastructure-failed attempt outcomes grant no automatic replay. A local launch environment may lower ceilings with CONTINUUM_CORRECTION_LIMITS, for example `{"planning":1,"schema":2,"substantive":2,"requests":12}`. New tasks persist the validated policy on their first attempt. Existing tasks keep their original ceilings. The existing UI controls the iteration count, automatic retries, deadline and proposal limit. A smaller custom iteration ceiling can restrict the entire workflow.

For an explicit strict NodeNext command targeting the proposed TypeScript file, preflight resolves path directives and literal relative imports from the candidate's parent directory. The lookup uses existing workspace permissions and the original scoped text reader. Relative paths cannot escape the project. The offline profile accepts Node builtin specifiers; the compiler and Node check whether the selected builtin and its declarations actually exist. Bare packages and implicit runtime extensions fall outside this narrow profile. NodeNext here is the pinned command with an explicit file argument. Project tsconfig aliases and general package resolution are outside this check.

Tree-sitter inspects named imports and direct declarations. Re-exports and complex export patterns with uncertain results defer to the compiler. Candidate preflight currently reads existing workspace modules and does not model sibling creations in the same batch. It cannot infer the correct expected output of arbitrary test code. Project/source evidence, exact approvals, static checks, runtime tests and independent behavioral review are still required. No preflight result creates an approval or changes a file.

During diagnostic correction the model schema excludes both a top-level creation action and a nested creation instruction for an existing reviewed file. Schema repair of an existing-file action also omits creation. The backend independently rechecks the target, its source hash, the instructions and the diff before approval. A provider output-length stop is recorded as output_limit, separate from disconnected transport and explicit cancellation.

Focused validation keeps the same limits. A preflight retry after a failed diagnostic proposal is substantive and can consume the final slot. A smaller correction schema can bind a unique source line, while source and output allocations are recorded separately. See docs/CONTEXT_INTELLIGENCE.md and docs/genesis/EXPERIMENT_008.md.

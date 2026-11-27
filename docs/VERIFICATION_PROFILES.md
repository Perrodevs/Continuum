# Verification profiles

| Profile | Available in the offline guest | Unavailable or scoped limitations |
| --- | --- | --- |
| TypeScript | Fixed strict `tsc` for selected `.ts`, `.mts`, and `.cts` entries. Checks syntax, TypeScript module resolution, exported types and signatures. Node TAP tests run separately. | Workspace dependencies and declaration files must be available in the reviewed snapshot or compiler. JSX, arbitrary project toolchains and general project builds are unavailable. |
| JavaScript | `node --check` and Node TAP. The runtime verifies modules loaded by those tests. | JSX, project-wide import graph validation, project lint scripts and builds are unavailable. |
| Python | Isolated AST parsing and `unittest`. The runtime verifies imports exercised by the tests. | Dedicated type analysis and arbitrary third-party tooling are unavailable. |
| Rust | Profiles can report proposed Rust changes as requiring Cargo checks and tests. | Cargo, Rust formatting and Clippy are unavailable in the guest. Host CI still builds and tests Continuum itself. |

TypeScript CLI shapes include `tsc --noEmit --strict --target es2022 tests/example.test.mts` and `tsc --noEmit --strict --target es2022 --module nodenext --allowImportingTsExtensions tests/example.test.mts`. Both preserve static checking. Propose a separate `node --test --test-reporter=tap tests/example.test.mts` check and review both exact snapshots individually. For `Require project build`, the engine displays a mandatory unavailable check, so the overall result remains incomplete.

Candidates are derived from extensions and the recognized objective. The profile does not infer test adequacy, validate unused dependencies or substitute for a framework's complete toolchain. Add supported exact checks with the existing `Propose …` syntax and use independent review for qualitative requirements. Project-specific build and analysis tooling need separately verified offline profiles.

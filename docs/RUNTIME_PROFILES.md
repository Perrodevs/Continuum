# Runtime profiles

The Apple Silicon runtime validates a command against its approved snapshot. Each registered profile has a fixed command schema, a pinned artifact identity, a minimum memory setting and the shared bounded timeout and output limits. Sandbox Manager checks the artifact hashes, displays available operations, storage and the last successful run, and can disable a profile. Disabling revokes unused approvals and stops its active guest. The command selects its profile. The app retains the offline images when a profile is disabled.

| Profile | Runtime | Allowed operations | Pinned guest inputs |
| --- | --- | --- | --- |
| Python | Alpine Python 3.14.10-r2 | `python3 -m unittest`, `python3 -I -m ast <selected.py>` | 52,008,320 bytes |
| JavaScript | Alpine Node.js 24.22.3-r0 | `node --check <selected JS>`, `node --test --test-reporter=tap <selected JS>` | 80,854,558 bytes including shared inputs |
| TypeScript | TypeScript 5.9.3 and Node.js 24.22.3 | `tsc --noEmit --strict --target es2022 <selected TS>`, `node --test --test-reporter=tap <selected TS>` | 84,723,871 bytes including shared inputs |
| Rust | Unavailable | Cargo check/test, fmt and Clippy are planned | No toolchain prepared |

Commands run from the read-only root of the selected copy. JavaScript accepts `.js`, `.mjs` and `.cjs`. TypeScript accepts `.ts`, `.mts` and `.cts`, using Node's erasable syntax for test execution. Type checking uses the pinned compiler and the explicit file argument. Project-defined compiler configuration, JSX, package installation and npm lifecycle hooks are outside these profiles. [Node.js TypeScript support](https://nodejs.org/docs/latest-v24.x/api/typescript.html) · [TypeScript noEmit](https://www.typescriptlang.org/tsconfig/noEmit.html)

Node supplements came from the signed Alpine 3.24 ARM64 index. Packages were checked against signed control metadata and the payload digest. TypeScript came from the official npm tarball, verified against the project's SHA-512 lockfile. Neither preparation tool runs installer scripts. See the package manifests for precise sources, sizes and hashes. [Node APK manifest](sandbox-alpine-node-packages.json) · [TypeScript manifest](sandbox-typescript-package.json)

Rust tooling remains deferred. An offline Cargo profile needs a pinned toolchain, reviewed manifests, a controlled dependency cache, and an explicit policy for build scripts and proc macros. Cargo can execute `build.rs` during compilation. A pure library fixture can target Linux ARM64 independently of Continuum's Swift helper, signing, WebView and native window behavior. [Cargo build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html)

# Continuum 1.0.0 production preflight

The engineering build remains **0.9.5 Alpha**. This pass started at `2890a98` and checked the macOS delivery process without signing for distribution, contacting the notary service or using the normal profile. The optional 0.9.6 model experiment is outside the current production path.

## Verified on this Mac

| Area | Evidence |
| --- | --- |
| Model discovery | The Rust regression checks installed chat keys, multiple valid loaded aliases, deduplication and exclusion of embedding aliases and invalid identifiers. The native disposable profile listed the two chat models installed in LM Studio. Selecting the already-loaded Qwen3.5 9B showed 8,192 loaded tokens. A draft setting of 16,384 showed 8,192 effective tokens. Neither the draft nor an inference request was sent. |
| Packaging checks | The version validator agrees across npm, Rust, Tauri and both lockfiles. Negative fixtures rejected a mismatched lockfile, an unexpected executable in the image layout, and an app symlink. |
| Local arm64 DMG | The app and embedded helper checks passed. The generated image mounted read-only and passed layout and checksum checks. It was 11,622,188 bytes with SHA-256 `2ec9def5477fd7374fa487176d97796a0c4a5596fdd78fcf2c6e6e8fea12f680`. Gatekeeper rejected it with `source=no usable signature`, as expected for the local artifact. The DMG stays outside Git. |
| Native app and database | A separate optimized bundle launched on arm64 macOS 27.0 using a fresh profile. SQLite reported schema 015, `integrity_check = ok` and no foreign-key violations. |
| Regression | 199 Rust, 37 frontend and two packaging tests passed. The standard Rust run left 31 opt-in scenarios ignored. Rust formatting, strict Clippy, frontend production compilation and the optimized native build passed. Offline guest execution remains covered by the 0.9.5 smoke and 0.9.4 full suite. |
| Resources | The host has 24 GiB of unified memory. macOS reported elevated pressure and about 1.9 GiB of swap in use during this pass. No new model load, comparative inference benchmark or offline guest run was started. LM Studio reported the running model allocation as 5.98 GB. This is a provider value rather than a measured process footprint. |

The follow-up delivery check compiles and uses an inline Developer ID team requirement. Running it on the local unsigned image with the exact expected digest failed at the signature check with `code object is not signed at all`. A valid Developer ID signature and notarized delivery image are required for positive verification. The follow-up passed 207 Rust, 39 frontend and four packaging tests, formatting, strict Clippy, frontend production compilation and an optimized arm64 validation build.

## Native backup and restore rehearsal

The optimized 0.9.5 build ran under a disposable application identifier on arm64 macOS 27.0. In Advanced settings, the backup validator accepted the copy made after saving the first fictional memory. A second fictional memory was saved after that copy. Following the normal restore confirmation, the restored database contained the first memory and excluded the later one. The native application showed the same result after quitting and reopening. SQLite independently reported schema 015, successful integrity checks and zero foreign-key violations for the restored database, the original 360 KiB copy and the 360 KiB safety copy. The safety copy retained both records. Repeat the checks with the final notarized build during the clean install and upgrade evaluation.

All 11 ignored `integrated_runtime_` tests passed in 129.71 seconds on this Mac, with one guest at a time and the pinned Alpine fixtures. They exercised Python, Node, strict TypeScript, report review, mutation review, command lifecycle, three interrupted-host recovery paths and the exact-bytes failure and success controls. This was independent of the standard 207-test Rust run.

## Latest local distribution rehearsal

The normal production bundle configuration built for arm64 with ad hoc signing. During staging, the app, audio helper and byte-matched embedded VM helper all reported a macOS 13.0 Mach-O deployment target. The new check rejected a separately compiled arm64 fixture requiring macOS 14.0. This verifies the build metadata and leaves actual installation on macOS 13.0 pending. All five packaging tests passed.

The local DMG mounted read-only, passed payload and checksum verification, then detached. It was 11,858,559 bytes with SHA-256 `29a920b08f9b656bf7bf99e6c979324e6b318a3430da77fb32cc941d7c991163`. The delivery verifier and Gatekeeper rejected it because it has no distribution signature. The SHA-256 stayed identical and the image remains outside Git.

## Chat reliability follow-up

The optimized 0.9.5 app launched with a fresh validation identifier. A disposable loopback fixture produced reasoning followed by an output-limit marker. The native Chat card showed the targeted error with zero assistant text. A separate complete reply remained visible. Both outcomes reopened after a clean restart. SQLite reported schema 015, integrity OK and zero foreign-key violations, with exactly two generation operations. The fixture's reasoning content was absent from stored messages. No model ran for this native check.

The real LM Studio backend fixture independently returned the requested literal text five times using the existing Qwen3.5 9B model. The standard 207 Rust, 39 frontend and five packaging tests passed, along with formatting, strict Clippy and the ad hoc signed arm64 validation build. [Matched budget and reasoning measurements](PERFORMANCE.md#095-chat-output-budget-follow-up)

## Telegram reliability follow-up

The companion passed a loopback lost-reply and reconnect regression, and the simulated Tauri UI confirmed that a second start defaults to remote cancellation off. The standard 207 Rust, 39 frontend and five packaging tests passed. The arm64 production configuration built and passed local staging. Its 11,807,493-byte DMG had SHA-256 `211e8f8db100e699c8bc36e20195470d3b6ff0680255782c10ae0a6835e79872`. Gatekeeper rejected it with `source=no usable signature`. The image is an engineering artifact and stays outside Git. Live Telegram acceptance remains separate. [Telegram companion](TELEGRAM_COMPANION.md)

## Provider requirements on Ventura

The installed Vite default already included Safari 16. The build now pins that target so dependency updates cannot raise it implicitly. The backend's macOS product-version check agreed with `sw_vers` on the macOS 27.0 validation host. A browser fixture supplied Ventura inventory to the actual Setup Wizard and showed the requirements for both unavailable providers. The wizard advanced without a model and enabled model selection after the fixture provided a reachable server. This checks the UX branch. Native Ventura and a full provider installation on it remain unverified. Rust (208), frontend (40) and packaging (5) passed, as did formatting, strict Clippy and the arm64 production build with local ad hoc signing.

## Native upgrade and old-backup restoration

An ad hoc signed arm64 validation bundle opened a fresh profile seeded with schema 014 from the checked-in migration files. The profile contained a fictional conversation, a partial streaming reply, one memory with its source receipt and a running generation journal entry. Startup created a schema 014 safety copy and upgraded the primary to 015. The native recovery screen marked the reply interrupted. Opening the conversation showed both original messages. Memory Core showed the stored memory.

The native backup panel validated the 014 copy, then restored it after separate confirmation. Restart preserved the partial text, memory and receipt. Independent SQLite checks on the primary and both safety copies found consistent FTS indexes, successful physical integrity checks and zero foreign-key violations. The primary contained one interrupted generation and its recovery checkpoint. Both backup manifests matched the snapshots' sizes, schemas and SHA-256 digests. The synthetic primary and its backups stayed outside Git.

A separate regression reproduced that a dangling WAL link was previously accepted. With the fix, that backup and a shared hard-link backup were rejected before changing the live test database. Repeat the native upgrade and restore with the final notarized artifact on the target OS.

## Keyboard navigation in exact tool reviews

A browser fixture using the real React inspector reproduced that denying a call returned focus to the page. With the fix, the review opened on a semantic heading. Denial, successful completion and expiration returned focus to the tool selector. When the user had already moved focus to an unrelated input, expiration left it there. The expiration and delayed delivery were simulated at the IPC boundary.

The optimized Apple Silicon validation bundle exercised the bundled read-only counter with the real backend in a disposable profile. Tab and Enter denied and approved exact reviews. WebKit returned focus to the selector after both keyboard and pointer denial and after the approved read. SQLite recorded three denied reviews with no dispatch time and two separately approved, completed reads across the validation runs. The profile passed schema 015, integrity and foreign-key checks. This is keyboard and accessibility-tree evidence. Spoken VoiceOver remains pending.

## Keyboard focus between Setup and Chat

The baseline native app focused the correct heading when advancing from Welcome to model selection. Closing Setup left focus on an unnamed container. With the fix, the optimized arm64 validation app focused the **Start a conversation** heading after **Finish later** and after **Open Chat** at the end of Setup. The Chat main section also has an accessible name for returning to an existing conversation.

The native check moved through the model-selection step with Shift+Tab and Enter, chose an example with the keyboard, attempted to submit it without a model, and completed Setup without choosing one. On returning to Chat, the heading had focus and the exact unsent draft remained in the composer. The disposable SQLite database reported schema 015, integrity OK, no foreign-key violations and no conversation or operation entries. The build was signed ad hoc. All 40 frontend tests passed. These checks used keyboard and WebKit accessibility-tree evidence. Spoken VoiceOver output remains pending.

## Source commit bound to the macOS bundle

Eight packaging tests passed. The release script rejected a dirty working tree and a clean checkout for the wrong requested SHA. It compiled the production arm64 bundle from `a5760ce64a02b209af6fe1ab36cb6adb20071b00` and included that commit in the signed Info.plist. Staging with the parent commit failed before creating an image. Staging with the reviewed commit passed the mounted bundle checks and generated an 11,866,861-byte local DMG with SHA-256 `e9f47965113015f069f840a2761b3bd6f52191d08a8c36523a94326f9cf38ef9`.

Editing the source commit field in a disposable copy caused strict `codesign` verification to fail with `invalid Info.plist`. The read-only delivery verifier and Gatekeeper rejected the engineering DMG at the distribution signature check. The digest remained unchanged. Positive Developer ID and notarization verification still needs an authorized signing identity and the resulting final artifact. [Release workflow](MACOS_DISTRIBUTION.md)

## Bundled SQLite advisory

The macOS arm64 lockfile audit with cargo-audit 0.23.0 and RustSec database revision `3eebb903ba6c43f60c57dc0e15fa61eef06231d1` originally reported RUSTSEC-2026-0459 for `libsqlite3-sys` 0.35.0. Continuum now uses `rusqlite` 0.42.0, `libsqlite3-sys` 0.40.0 and bundled SQLite 3.54.1. The updated audit reported zero vulnerabilities. Its lockfile warnings retained a build-time `paste` proc macro and three crates absent from the Apple Silicon dependency graph. npm reported zero vulnerabilities with both the production-only and full dependency scans. These are advisory database results for the tested lockfiles. [RustSec advisory](https://rustsec.org/advisories/RUSTSEC-2026-0459.html) · [rusqlite 0.42.0](https://github.com/rusqlite/rusqlite/releases/tag/v0.42.0)

The optimized arm64 validation bundle contained SQLite 3.54.1 and passed strict ad hoc signature verification. It opened a disposable profile written with the previous engine, passed the native full integrity and FTS check, validated and restored its existing schema 014 backup, and retained the conversation, memory source receipt and one interrupted operation on schema 015. A separate snapshot of the disposable profile was verified before the test. All 209 standard Rust tests, 40 frontend tests, eight packaging tests, formatting and strict Clippy passed. The isolated guest smoke test passed both exact-byte controls and no-replay verification in 5.83 s.

## Notarization input and output isolation

The notarization command copies the signed DMG into a private staging directory and uses that same copy for signature inspection, upload and stapling. It checks the approved digest before uploading and after Apple's response. After ticket and payload verification, it writes the delivery copy and its checksum in a fresh sibling directory. The pre-notarization DMG stays intact. Eleven packaging tests passed. Stubbed service responses showed that replacing the original while an upload is in progress does not change the uploaded bytes and that changing the staged bytes stops stapling. On the real arm64 local image, the CLI rejected an incorrect digest and then rejected the correct-digest image at the macOS distribution signature check. Both checks happened before service contact. The source SHA-256 matched afterwards and staging was cleaned up. Submission, stapling and signed delivery against Apple remain unverified.

## Installed bundle comparison

The read-only delivery verifier can compare an installed app with the reviewed image and require a strict installed signature and Gatekeeper execute assessment. Thirteen packaging tests passed, including byte, executable-bit, symlink and extra-entry controls. An engineering copy extracted from the arm64 image built at `30749e3` matched the source mounted read-only. Appending one byte to the copied Info.plist caused the comparison to name and reject that file. The source image retained SHA-256 `e680a2d70cd9a97626a43c24d25ab09d9906ad4c47f73cba5b1bebdeeb372dc3`. The public distribution command rejected the same engineering DMG at the signature gate even with the exact digest. A positive Gatekeeper assessment and clean first launch require the signed, notarized candidate. [Installed-copy check](MACOS_DISTRIBUTION.md#local-automation)

## 0.9.5 full local regression

The clean source revision `d14aef57ef569c7e2bd03077829320523a57bab6` passed 210 standard Rust tests, 40 frontend tests and 13 packaging tests. The standard Rust run left 31 opt-in tests ignored. Rust formatting, strict Clippy and optimized Apple Silicon compilation passed.

All 11 `integrated_runtime_` tests ran separately, serially, in 129.41 seconds on an Apple M5 Pro with macOS 27.0. The fixtures exercised real offline Alpine ARM64 guests, Python, Node, strict TypeScript, approved report and mutation review, cancellation, timeouts, three parent-crash paths and exact-byte success and failure controls. The four pinned guest artifacts had unchanged SHA-256 hashes after the run. The tests used disposable databases and workspaces.

The clean build stamped the reviewed revision into the ad hoc signed arm64 app. Its 11,891,074-byte engineering DMG passed its checksum, payload, embedded-helper and Mach-O deployment-target checks. A disposable copy matched the mounted bundle. SHA-256 was `c7c268d8209fff1a2650d84cb852250a940b530e0ce9ea8356736db895410d3d`. Gatekeeper rejected the DMG with `source=no usable signature`. This verifies the engineering artifact and leaves distribution signing, notarization and clean installation unverified.

## 1.0.0 stable source build

Source `693e0e1d7f4b7ba6b1239ba0b245d5596ffac668`. On Apple M5 Pro with macOS 27.0, the clean checkout installed the npm lockfile with `npm ci`. All 210 standard Rust, 40 frontend and 13 packaging tests passed. The standard Rust run left 31 opt-in tests ignored. Formatting, strict Clippy and the optimized arm64 build passed. All 11 real offline guest scenarios passed separately in 132.35 seconds. All four pinned Alpine artifacts retained their SHA-256 digests.

The app bundle verified the source commit, version 1.0.0, Apple Silicon architecture and helper entitlements. The local engineering DMG passed payload and checksum checks. It was 11,890,219 bytes with SHA-256 `6ea3da4fc637edea27916526e16e67771082e4da4f9158a399ec882f7dd6562f`.

The native validation bundle used a fresh isolated app identifier. Setup found Qwen3.5 9B loaded by LM Studio at 8,192 tokens. The first Chat reply was `Continuum local 1.0.0 ready.`. The first Agent proposal contained a literal backslash and n in place of the newline, and review left it unapplied. A second plan with the exact file content directive produced the correct diff. The operator approved the file separately, applied it, reviewed the two input hashes, and approved one offline `python3 -m unittest` run. One independent test passed with exit 0 in 2,365 ms including guest cleanup. The original test file stayed byte-identical.

On restart, Chat reopened its reply and Agent showed the task as fully verified with the original execution receipt. The native backup UI validated and restored a synthetic schema 014 backup. Its schema 015 primary passed integrity and foreign-key checks and kept the original partial reply marked interrupted. The automatic safety copy contained exactly the same one command receipt and Chat reply as before restart. The old backup checksum stayed unchanged.

The owner reported that VoiceOver works. The prior independent evidence covers keyboard, focus and the accessibility tree. Spoken announcements were not recorded for each screen. [Acceptance checklist](RELEASE_READINESS.md) · [Build from source](INSTALLATION.md#build-from-source-on-apple-silicon)

Developer ID, notarization and clean installation at the declared macOS floor apply to a future prebuilt download. The local DMGs and their Gatekeeper results above remain engineering evidence. [Distribution workflow](MACOS_DISTRIBUTION.md)

# macOS distribution

Continuum builds for Apple Silicon with a declared macOS 13.0 minimum. The 0.9.5 production preflight found an Apple Development identity and zero valid Developer ID Application identities. The local ad hoc build is for engineering validation. Developer Program membership and a usable notarization profile have yet to be established.

The native deployment target and the model provider's requirements are checked independently. The desktop frontend pins Safari 16 for JavaScript and CSS transforms because the app uses the host's WKWebView. This is a build setting. Qualify the WebView APIs, setup without a model and local data recovery on Ventura with the final build. Fresh installation of current LM Studio or Ollama and a first real Chat reply need separate testing on a provider-supported macOS release. A Ventura AI compatibility claim additionally needs an actual provider that supports Ventura. [Tauri WebView reference](https://v2.tauri.app/reference/webview-versions/) · [LM Studio requirements](https://lmstudio.ai/docs/app/system-requirements) · [Ollama requirements](https://docs.ollama.com/macos)

## Local automation

Run from the project root with Xcode, Node.js, Rust and Python 3.11 or later. Review the dependency lockfiles and use the repository's standard setup and test commands. The script checks the Tauri, npm and Rust versions, including both lockfiles, before any command. It strips Tauri's automatic certificate-import and notarization variables from its build subprocess. An upload is a separate action. Package checks cover the exact arm64 app, audio helper, and VM helper bytes embedded in the main executable.

Set `REVIEWED_COMMIT` to the full SHA of the approved source revision. Supplying it makes the build check the Git checkout before and after compilation. It writes the SHA into the application Info.plist before signing, using a temporary Tauri configuration. Staging, notarization and final verification compare the mounted app with the supplied SHA. A build stamped with a different commit is rejected even when the application version matches. This records the reviewed source revision under the build process and the app signature. Reproducing the exact bytes also depends on the build environment. [Tauri packaging configuration](https://v2.tauri.app/reference/config/#infoplist-1)

```sh
python3 tools/release/macos-release.py build --source-commit "$REVIEWED_COMMIT"
release=src-tauri/target/aarch64-apple-darwin/release
python3 tools/release/macos-release.py stage "$release/bundle/macos/Continuum.app" \
  /absolute/existing/parent/new-local-validation-dir --build-dir "$release/build" \
  --source-commit "$REVIEWED_COMMIT"
```

The destination must be new and outside this repository. The script checks the image, mounts it read-only and verifies that it contains just the app directory and its Applications link before writing `SHA256SUMS.txt`. Keep the ad hoc image within engineering validation. It fails distribution Gatekeeper checks. For an engineering build with local edits, omit `--source-commit` on both commands. Run `python3 -m unittest discover -s tools/release -p 'test_*.py'` for the packaging regressions.

When the Apple team authorizes distribution, pass `--identity "$APPLE_SIGNING_IDENTITY" --team "$TEAM_ID"` to both commands. Provide the human-readable certificate name including the Team ID suffix. Use a different new output path. Confirm the resulting pre-notarization SHA-256 and get explicit approval before running:

```sh
python3 tools/release/macos-release.py notarize "$REVIEWED_DMG" \
  --build-dir "$release/build" --team "$TEAM_ID" --keychain-profile "$NOTARY_PROFILE" \
  --confirm-upload-sha256 "$REVIEWED_SHA256" --source-commit "$REVIEWED_COMMIT"
```

The upload command takes a private copy of the signed DMG. It checks the approved SHA-256 and verifies the team and payload on that copy before submitting it. A new sibling directory named `<reviewed-stem>-notarized` is reserved before the upload to reject concurrent submissions from the same source path. After Apple's `Accepted` response it checks the submitted digest again, staples the copy, validates the ticket, runs Gatekeeper and rechecks the mounted payload. The reviewed input stays intact. The command prints the final DMG path in the reserved directory. Use that `.notarized.dmg` and its `.notarized.sha256` sidecar for delivery review. The operator supplies the preconfigured Keychain profile and tests installation separately. [Account enrollment](https://developer.apple.com/help/account/membership/program-enrollment/) · [Signing requirements](https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements/)

Use the independently reviewed **final** digest after stapling to verify the artifact in a separate read-only pass:

```sh
python3 tools/release/macos-release.py verify-delivery "$NOTARIZED_DMG" \
  --build-dir "$release/build" --team "$TEAM_ID" --expected-sha256 "$FINAL_SHA256" \
  --source-commit "$REVIEWED_COMMIT"
```

The verifier checks the exact bytes before and after inspection, evaluates the Developer ID team requirement, validates the existing ticket, runs Gatekeeper and checks the mounted app and embedded helpers. It runs without notarization credentials or changes to the image. Both staging and final verification inspect the executables' Mach-O deployment targets against the minimum macOS version in the bundle. Clean installation on that version remains a separate check.

When the reviewer has a copy from the approved DMG, add `--installed-app "$INSTALLED_APP"` to the same command. It compares directory entries, file contents, executable bits and symbolic link destinations with the read-only image. It then verifies the installed bundle signature and runs the host's Gatekeeper execute assessment. File ownership, timestamps and extended attributes are outside the content comparison, so a copy can retain normal quarantine metadata. This check leaves the installed bundle and DMG untouched. Perform the actual first launch and upgrade separately on each supported test host. [Apple distribution testing](https://developer.apple.com/documentation/xcode/packaging-mac-software-for-distribution)

## Build and inspect

1. On the authorized signing Mac, have the team owner provide a valid **Developer ID Application** identity and its private key in Keychain. Pass the full certificate name as `APPLE_SIGNING_IDENTITY`. The same setting signs the helpers at build time and the app during Tauri bundling. Use the full name starting with `Developer ID Application: `, so the embedded helper takes the release signing path. Run from a clean checkout in a shell without Tauri's automatic notarization variables.
2. Run `npm ci`, `npm test` and `cargo test --locked --manifest-path src-tauri/Cargo.toml`, then build from the reviewed SHA with the release script above. Keep the versioned output outside Git. No signing or notarization credentials go in the repo.
3. Verify the application with `codesign --verify --deep --strict --verbose=2 <app>`. Inspect app and helper signatures with `codesign -dv --verbose=4 <file>` and `codesign -d --entitlements :- <file>`. Require the same Developer ID team, Hardened Runtime, a secure timestamp and the expected signing identifier for every executable. The app and its nested `Contents/MacOS/continuum-audio` use audio-input and include the microphone-purpose text in the bundle. Tauri re-signs the nested helper, so verify its final identifier before testing TCC continuity. The Cargo output `continuum-vz` is signed **before** embedding and carries only the virtualization entitlement. Verify the executable extracted by the runtime as well. The outer bundle signature cannot sign the bytes of the embedded helper.

## Stage, notarize and validate

1. Put only the verified app and an Applications link in a clean staging directory. Create a read-only UDZO DMG with `hdiutil create -format UDZO -volname Continuum -srcfolder <staging> <dmg>`. Sign the image with `codesign --sign "$APPLE_SIGNING_IDENTITY" --identifier dev.posho.continuum.dmg --timestamp <dmg>`. Verify the image signature and open or mount read-only to confirm contents. Developer ID Installer is needed only for a separately chosen installer package.
2. Have the authorized operator provision a Keychain profile with `xcrun notarytool store-credentials` using Apple's supported account authentication. Once upload is authorized, use the release script with the reviewed SHA-256. Require Apple's `Accepted` status and retain the submission identifier outside public artifacts. Inspect the official log on rejection. If Apple accepted the submission and a local follow-up step failed, keep the identifier and reviewed input to diagnose the failure before trying another upload.
3. Run `spctl --assess --type open --context context:primary-signature -vv <dmg>` on the stapled distribution. On a clean macOS account or representative Mac, install from the image with normal Gatekeeper behavior and launch it. Use `verify-delivery --installed-app` with the reviewed build inputs for exact comparison and Gatekeeper assessment. On hosts without the build inputs, separately assess the installed app with `spctl --assess --type execute -vv <installed-app>` and associate the result with the reviewed DMG hash. Verify first launch, a clean upgrade with fictional data, Keychain/TCC behavior and an approved guest execution. Include the oldest supported macOS in compatibility testing. If the app is also distributed separately, create and validate its own notarized delivery artifact.
4. Record the final artifact SHA-256, supported versions, actual results and signature verification. Keep Gatekeeper enabled throughout.

The Developer ID path, notarization, stapling, clean installation and credential transition remain release gates until exercised on the actual signed artifact. [Apple code signing](https://developer.apple.com/documentation/xcode/creating-distribution-signed-code-for-the-mac/) · [Apple packaging](https://developer.apple.com/documentation/xcode/packaging-mac-software-for-distribution) · [Apple notarization](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution) · [Tauri signing](https://v2.tauri.app/distribute/sign/macos/)

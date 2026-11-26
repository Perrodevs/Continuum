# Sandbox setup

## Verified local guest

Apple Virtualization.framework and Xcode/Swift are present on this Apple Silicon Mac. The developer helper was compiled with warnings as errors, signed locally with an ad hoc signature and the `com.apple.security.virtualization` entitlement, and passed strict codesign verification. No administrator access or security settings changes were needed.

The selected release is Alpine **v3.24.4 aarch64**, verified with the detached release signature pinned to **0482 D840 22F5 2DF1 C4E7 CD43 293A CD09 07D9 495A** and with the published SHA-256. The ISO kernel is a compressed EFI wrapper and failed direct startup with VZErrorDomain:1. Extracting its bounded raw ARM64 Image fixed the boot.

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| alpine-virt-3.24.4-aarch64.iso | 93,464,576 | `cf88d8ba67389d20d9ed307366b52e487c15d7d3ee3233b62b95f709daa1d430` |
| alpine-minirootfs-3.24.4-aarch64.tar.gz | 4,029,843 | `4b14c18f7e90a063b61462ea1462a5732c154bf6adad594974fe6487cd98a8de` |
| Raw Image extracted from ISO | 36,306,944 | `a2cecb9b6fdbd83e87bd43c8040de67300d5b8dde1fc50c34714faa272888f17` |
| Official initramfs extracted from ISO | 10,167,867 | `a0aca3b06df6b029711099e78cf01635f53331754d14af608f87bf9254630bac` |
| Generated offline Python initramfs, measured run | 15,701,376 | `a7ec7d0b75d7e017284c379b61fa5b1f1c31e1296b4428cf7be161e04d0d6c7a` |
| Generated calculator initramfs, measured run | 15,701,688 | `6b9300067035a7e3a4636192d749f4deed06ad051fc97c30cf23010c0755da27` |

The main/aarch64 APKINDEX was verified with the repository key from the signed minirootfs. For 17 packages the bootstrap verified the detached control signature, the index control hash and the control record's SHA-256 for the payload. The resulting guest used Python **3.14.10-r2** with standard unittest. The [package log](sandbox-alpine-packages.json) records individual versions, license identifiers, sizes and SHA-256 values. The diagnostic does not use the downloaded, incomplete netboot archive. Build all artifacts outside the repository and never include them in a push.

The generated rootfs includes mixed licenses. Reviewed package metadata includes PSF-2.0, Apache-2.0, MIT and GPL/LGPL components. The downloadable Alpine image and our modified initramfs are local inputs only. Redistribution requires a component-level notice and applicable source-offer review before bundling any guest image.

## Reproduce

1. Fetch the ISO, minirootfs, detached signatures and SHA-256 files from the official Alpine release directory. Fetch the release key from Alpine's download page. Pass each set to `tools/sandbox/verify-alpine-release.py`.
2. Use `extract-alpine-virt.py --verified-sha256` with the verified ISO hash and `prepare-alpine-python.py --verified-sha256` with the verified minirootfs hash. Preparation downloads official APKs on the host only. Use a private temporary output directory.
3. Compile `vz-preflight.swift` with `swiftc -warnings-as-errors`. Sign the standalone helper locally with the Virtualization entitlement and verify its signature.
4. Run `boot-smoke` or `verify-guest` with the canonical paths and SHA-256 of the raw kernel and selected initramfs. The optional Rust calculator fixture binds the two applied files to an exact snapshot and runs the fixed developer harness if the staged asset path is supplied.
5. Keep production command admission closed until the application runner, per-command approvals, lifecycle tracking and crash cleanup have passed separately.

Sources: [Alpine release files](https://dl-cdn.alpinelinux.org/alpine/v3.24/releases/aarch64/) · [Alpine signing key](https://alpinelinux.org/keys/ncopa.asc) · [Official aarch64 APK repository](https://dl-cdn.alpinelinux.org/alpine/v3.24/main/aarch64/) · [Apple Virtualization entitlement](https://developer.apple.com/documentation/virtualization/adding-the-virtualization-entitlement-to-your-project)

The verified inputs and signed local helper were retained under the app-support `sandbox-artifacts/alpine-3.24.4-arm64` directory for the next engineering pass. Disposable workspace copies and generated per-run images were removed after the tests.

## Runtime Integration setup

Apple Silicon with Virtualization.framework and the two previously verified Alpine artifacts is required. Keep Image (36,306,944 bytes) and base.initramfs.gz (15,701,376 bytes) in the application data subdirectory sandbox-artifacts/alpine-3.24.4-arm64. Rust pins both SHA-256 digests and rejects mismatches before launch. Swift, Xcode command line tools and ad hoc signing are required for source builds. Public distribution signing and notarization were outside this local integration.

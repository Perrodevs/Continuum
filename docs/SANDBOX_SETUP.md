# Sandbox setup

Apple Virtualization is already present on this Apple Silicon Mac, and Xcode/Swift are installed. The next missing dependency is a pinned, trusted ARM64 Linux kernel and matching initramfs. Use an approved official source and verify release provenance and hashes. Alpine's official ARM64 Virtual image is roughly 89 MiB on the checked release index. Treat that ISO only as a candidate source, since extractability, compatible boot artifacts and the offline Python payload have not been verified. Allow roughly 1–2 GiB for staged artifacts and disposable storage during initial testing. A guest helper and Python must be available inside the guest without enabling guest networking.

The native developer probe requires no image. Build `tools/sandbox/vz-preflight.swift` with the installed `swiftc` and call `probe`. For the subsequent developer smoke test, use the same helper with `boot-smoke <kernel> <initramfs> <kernel-sha256> <initramfs-sha256>` once the files and helper signing with the `com.apple.security.virtualization` entitlement are verified. The helper sets a 30-second deadline; a timed-out helper is not evidence of guest cleanup. A boot-and-stop result cannot enable app execution.

No runtime installation, image download or system security changes are part of the current milestone work. See [pending user actions](../PENDING_USER_ACTIONS.md).

Sources: [Apple Linux VM sample](https://developer.apple.com/documentation/virtualization/running-linux-in-a-virtual-machine) · [Apple Virtualization entitlement](https://developer.apple.com/documentation/virtualization/adding-the-virtualization-entitlement-to-your-project) · [Alpine ARM64 release files](https://dl-cdn.alpinelinux.org/alpine/latest-stable/releases/aarch64/)

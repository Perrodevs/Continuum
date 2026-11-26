# Runtime Integration · 0.3.2 Alpha

Agent Plan can propose a structured command. In Act, the user selects reviewed UTF-8 inputs, prepares a disposable snapshot, reviews the exact command and limits, then approves and starts it. The runtime coordinator validates the current workspace identity, permission and approval in Rust. It consumes the approval and opens a journal entry in one SQLite transaction. The browser view receives read-only progress and sends explicit approval, start and cancellation requests through Tauri IPC.

The macOS arm64 build compiles the Swift Virtualization.framework adapter with Xcode tools and ad hoc signs it with the virtualization entitlement. The build embeds the signed bytes. The coordinator stages only those bytes in a private temporary directory, verifies identity and the code signature, and checks pinned Alpine 3.24.4 ARM64 artifacts. The helper hashes its actual boot inputs before creating the VM. It accepts validated offline profiles. The app exposes no host execution fallback.

The guest has no storage device, external network device, directory share or host socket. The selected files are imported into a read-only guest root as data. The trusted guest checks user, group, effective capabilities, environment, mounts, network and storage before it starts the test workload. The Python workload runs as UID/GID 65534 with bounded processes, file descriptors, writable scratch and output. The host assigns CPU, RAM and a wall-time limit. See [security model](SANDBOX_SECURITY_MODEL.md).

SQLite migration 007 adds an execution table keyed by the single-use approval ID, which is also the operation correlation ID and ephemeral guest session identity. The journal records the start, result and verification checkpoint. A command-linked task requires an explicit verification action and current input hashes. Agent replanning can read bounded previous-run diagnostics in the same workspace and session as untrusted evidence.

The Rust integration path ran real Alpine, including a complete Qwen-backed calculator workflow, cancellation, a timeout, bounded live output and recovery after an abrupt parent exit. Review of the WebView interactions is pending the graphical session. Arbitrary guest file export remains disabled. Reviewed reports are covered under Runtime Expansion. [Runtime protocol](RUNTIME_PROTOCOL.md) · [Command approvals](COMMAND_APPROVALS.md) · [Verification](SANDBOX_VERIFICATION.md)

## Runtime Expansion

The runtime now accepts multiple profiles with distinct pinned layer identities and one-time approvals. See [Runtime Expansion](RUNTIME_EXPANSION.md).

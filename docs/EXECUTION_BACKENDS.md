# Execution backends

The local probe looks for installation indicators for Apple containers, Docker, Podman, Lima/Colima, Tart and sandbox-exec. Only sandbox-exec was detected in the measured macOS arm64 environment. An indicator is unverified. The probe does not launch the discovered programs or grant them access.

A candidate for later testing is an explicitly configured disposable virtual machine. Its guest should have no network device or host-agent forwarding, receive only a bounded workspace snapshot, use an unprivileged account, and enforce time, output, disk and memory limits. Verify process-tree termination and cleanup with disposable fixtures before enabling execution. Apple documents that its integrated container-machine mode mounts the home directory and forwards SSH, which is incompatible with this design.

References: [Apple Virtualization](https://developer.apple.com/documentation/Virtualization) and [Apple container-machine isolation tradeoffs](https://github.com/apple/container/blob/main/docs/container-machine.md).

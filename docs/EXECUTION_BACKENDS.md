# Execution backends

The local probe looks for installation indicators for Apple containers, Docker, Podman, Lima/Colima, Tart and sandbox-exec. Only sandbox-exec was detected in the measured macOS arm64 environment. An indicator is unverified. The probe does not launch the discovered programs or grant them access.

A candidate for later testing is an explicitly configured disposable virtual machine. Its guest should have no network device or host-agent forwarding, receive only a bounded workspace snapshot, use an unprivileged account, and enforce time, output, disk and memory limits. Verify process-tree termination and cleanup with disposable fixtures before enabling execution. Apple documents that its integrated container-machine mode mounts the home directory and forwards SSH, which is incompatible with this design.

References: [Apple Virtualization](https://developer.apple.com/documentation/Virtualization) and [Apple container-machine isolation tradeoffs](https://github.com/apple/container/blob/main/docs/container-machine.md).

## 0.3.2 macOS evaluation

The local read-only Swift probe reported `VZVirtualMachine.isSupported == true` and zero default network or directory-sharing devices on a new `VZVirtualMachineConfiguration`. The hypervisor availability system indicator also returned true. The probe did not boot a guest, load an image, or test production signing. A blank configuration is not proof of runtime isolation.

| Candidate | Evidence and decision |
| --- | --- |
| Direct Apple Virtualization | Host API available. Prefer evaluating an ARM64 Linux guest with no network device or live host directory share, offline boot artifacts, and an explicit bounded input channel. Validate the app or helper signing requirements and guest cleanup before integration. |
| Apple container CLI | Absent on the current host. Its reference documents root filesystem, user and mount controls. A pinned release and real no-network behavior require a guest test. Exclude integrated container-machine mode, which shares the host home and forwards SSH. |
| Lima/Colima, Docker, Podman, Tart | Installation indicators absent. Availability alone cannot verify default mounts, networking, credential forwarding or cleanup. |
| sandbox-exec | Present. No verified standalone execution path for the required isolation. |

References: [Apple Linux VM example](https://developer.apple.com/documentation/virtualization/running-linux-in-a-virtual-machine), [VZ network devices](https://developer.apple.com/documentation/virtualization/vzvirtualmachineconfiguration/networkdevices), [Apple container CLI options](https://github.com/apple/container/blob/main/docs/command-reference.md) and [Lima mount configuration](https://lima-vm.io/docs/config/mount/).

// Standalone developer diagnostic. It has no workspace or guest command interface.
import Foundation
import CryptoKit
import Virtualization

struct PreflightError: Error {
    let message: String
}

func localRegularFile(_ input: String) throws -> URL {
    let url = URL(fileURLWithPath: input).standardizedFileURL
    let type = try url.resourceValues(forKeys: [.isRegularFileKey, .isSymbolicLinkKey, .fileSizeKey])
    guard input.hasPrefix("/"), type.isRegularFile == true, type.isSymbolicLink != true,
          type.fileSize.map({ $0 > 0 }) == true,
          url.resolvingSymlinksInPath() == url else {
        throw PreflightError(message: "Boot artifacts must be nonempty regular files at canonical absolute paths.")
    }
    return url
}

func fingerprint(_ url: URL) throws -> String {
    let file = try FileHandle(forReadingFrom: url)
    defer { try? file.close() }
    var digest = SHA256()
    var size = 0
    while let block = try file.read(upToCount: 128 * 1024), !block.isEmpty {
        size += block.count
        guard size <= 256 * 1024 * 1024 else {
            throw PreflightError(message: "Each smoke-test boot artifact must be at most 256 MiB.")
        }
        digest.update(data: block)
    }
    return digest.finalize().map { String(format: "%02x", $0) }.joined()
}

func report(_ evidence: [String: Any]) throws {
    let json = try JSONSerialization.data(withJSONObject: evidence, options: [.sortedKeys])
    print(String(decoding: json, as: UTF8.self))
}

func bootSmoke(_ configuration: VZVirtualMachineConfiguration, evidence: [String: Any]) {
    let vm = VZVirtualMachine(configuration: configuration)
    // Only this dedicated diagnostic exits on deadline. Failed cleanup is never reported as verified.
    DispatchQueue.global().asyncAfter(deadline: .now() + .seconds(30)) {
        FileHandle.standardError.write(Data("Boot diagnostic timed out; cleanup is unverified.\n".utf8))
        _exit(124)
    }
    vm.start { result in
        switch result {
        case .failure:
            FileHandle.standardError.write(Data("Virtualization guest failed to start.\n".utf8))
            exit(1)
        case .success:
            if vm.state == .stopped {
                finishSmoke(evidence)
            } else if vm.canStop {
                vm.stop { error in
                    guard error == nil, vm.state == .stopped else {
                        FileHandle.standardError.write(Data("Guest stop could not be verified.\n".utf8))
                        exit(1)
                    }
                    finishSmoke(evidence)
                }
            } else {
                FileHandle.standardError.write(Data("Guest is not in a stoppable state.\n".utf8))
                exit(1)
            }
        }
    }
    RunLoop.main.run()
}

func finishSmoke(_ evidence: [String: Any]) -> Never {
    var output = evidence
    output["guest_started"] = true
    output["guest_stopped"] = true
    // A native lifecycle signal is not an in-guest isolation or execution test.
    do { try report(output) } catch { exit(1) }
    exit(0)
}

func inspect(_ args: [String]) throws -> [String: Any] {
    let config = VZVirtualMachineConfiguration()
    config.cpuCount = 1
    config.memorySize = 1024 * 1024 * 1024
    config.networkDevices = []
    config.directorySharingDevices = []
    config.socketDevices = []
    config.storageDevices = []
    config.serialPorts = []

    var evidence: [String: Any] = [
        "hardware_supported": VZVirtualMachine.isSupported,
        "network_devices": config.networkDevices.count,
        "directory_shares": config.directorySharingDevices.count,
        "socket_devices": config.socketDevices.count,
        "storage_devices": config.storageDevices.count,
        "serial_ports": config.serialPorts.count,
        "cpu_count": config.cpuCount,
        "memory_mib": config.memorySize / 1024 / 1024,
        "configuration_validated": false,
        "guest_started": false,
    ]

    if args == ["probe"] {
        return evidence
    }
    let validating = args.count == 3 && args[0] == "validate"
    let smoke = args.count == 5 && args[0] == "boot-smoke"
    guard validating || smoke else {
        throw PreflightError(message: "Use probe, validate <kernel> <initramfs>, or boot-smoke <kernel> <initramfs> <kernel-sha256> <initramfs-sha256>.")
    }
    let kernel = try localRegularFile(args[1])
    let initramfs = try localRegularFile(args[2])
    if smoke {
        guard try fingerprint(kernel) == args[3].lowercased(),
              try fingerprint(initramfs) == args[4].lowercased() else {
            throw PreflightError(message: "Boot artifacts did not match the expected SHA-256 values.")
        }
    }
    let boot = VZLinuxBootLoader(kernelURL: kernel)
    boot.initialRamdiskURL = initramfs
    boot.commandLine = "panic=1"
    config.bootLoader = boot
    do {
        try config.validate()
    } catch {
        // The native reason can include the absolute path of an input artifact.
        throw PreflightError(message: "Virtualization rejected the configuration. Check boot artifacts and the signing entitlement.")
    }
    evidence["configuration_validated"] = true
    if smoke { bootSmoke(config, evidence: evidence) }
    return evidence
}

do {
    try report(inspect(Array(CommandLine.arguments.dropFirst())))
} catch let error as PreflightError {
    FileHandle.standardError.write(Data((error.message + "\n").utf8))
    exit(1)
} catch {
    FileHandle.standardError.write(Data("Could not inspect the supplied boot files.\n".utf8))
    exit(1)
}

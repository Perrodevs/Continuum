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
        case .failure(let error):
            let failure = error as NSError
            let underlying = failure.userInfo[NSUnderlyingErrorKey] as? NSError
            let detail = underlying.map { " underlying=\($0.domain):\($0.code)" } ?? ""
            FileHandle.standardError.write(Data("Virtualization guest failed to start (\(failure.domain):\(failure.code)\(detail)).\n".utf8))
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

final class ConsoleCapture: @unchecked Sendable {
    private let lock = NSLock()
    private var bytes = Data()
    private var exceeded = false

    func append(_ chunk: Data) {
        lock.lock()
        defer { lock.unlock() }
        let remaining = 128 * 1024 - bytes.count
        exceeded = exceeded || chunk.count > remaining
        bytes.append(contentsOf: chunk.prefix(remaining))
    }

    func exceededLimit() -> Bool {
        lock.lock()
        defer { lock.unlock() }
        return exceeded
    }

    func transcript() throws -> String {
        lock.lock()
        defer { lock.unlock() }
        guard !exceeded else { throw PreflightError(message: "Guest console exceeded the diagnostic limit.") }
        return String(decoding: bytes, as: UTF8.self)
    }
}

func diagnosticResult(_ text: String) throws -> [String: Any] {
    var records: [String: String] = [:]
    for line in text.components(separatedBy: .newlines) {
        for key in ["STDOUT", "STDERR", "EXIT"] {
            let prefix = "CONTINUUM_" + key + " "
            if line.hasPrefix(prefix) {
                guard records[key] == nil else { throw PreflightError(message: "Duplicate guest diagnostic record.") }
                records[key] = String(line.dropFirst(prefix.count))
            }
        }
    }
    guard let stdout = records["STDOUT"].flatMap({ Data(base64Encoded: $0) }),
          let stderr = records["STDERR"].flatMap({ Data(base64Encoded: $0) }),
          let exitCode = records["EXIT"].flatMap(Int.init), (0...255).contains(exitCode),
          stdout.count + stderr.count <= 64 * 1024 else {
        throw PreflightError(message: "Guest exited without a complete bounded diagnostic result.")
    }
    return [
        "stdout": String(decoding: stdout, as: UTF8.self),
        "stderr": String(decoding: stderr, as: UTF8.self),
        "exit_code": exitCode,
    ]
}

func verifyGuest(_ configuration: VZVirtualMachineConfiguration, evidence: [String: Any], console: Pipe, fixture: String) {
    let capture = ConsoleCapture()
    let reader = DispatchGroup()
    reader.enter()
    DispatchQueue.global().async {
        defer { reader.leave() }
        while let chunk = try? console.fileHandleForReading.read(upToCount: 4096), !chunk.isEmpty {
            capture.append(chunk)
        }
    }
    let vm = VZVirtualMachine(configuration: configuration)
    let began = ProcessInfo.processInfo.systemUptime
    let timer = DispatchSource.makeTimerSource(queue: .main)
    let cutoff: Double = fixture == "timeout" ? 5 : 25
    var bootedAt: Double?
    var stopRequestedAt: Double?
    var stopReason: String?
    let interrupt = DispatchSource.makeSignalSource(signal: SIGINT, queue: .main)
    signal(SIGINT, SIG_IGN)
    func stop(_ reason: String) {
        guard stopReason == nil else { return }
        stopReason = reason
        stopRequestedAt = ProcessInfo.processInfo.systemUptime
    }
    interrupt.setEventHandler { stop("cancelled") }
    interrupt.resume()
    timer.schedule(deadline: .now(), repeating: .milliseconds(25))
    timer.setEventHandler {
        let elapsed = ProcessInfo.processInfo.systemUptime - began
        if vm.state == .stopped, let bootedAt {
            timer.cancel()
            try? console.fileHandleForWriting.close()
            guard reader.wait(timeout: .now() + .seconds(1)) == .success else {
                FileHandle.standardError.write(Data("Could not drain the guest console after stop.\n".utf8))
                exit(1)
            }
            do {
                if capture.exceededLimit() && stopReason == nil {
                    stopReason = "output_limit"
                }
                var output = evidence
                output["guest_started"] = true
                output["guest_stopped"] = true
                output["start_seconds"] = bootedAt - began
                output["lifecycle_seconds"] = elapsed
                output["diagnostic_timed_out"] = stopReason == "timeout"
                output["diagnostic_cancelled"] = stopReason == "cancelled"
                output["console_limit_exceeded"] = stopReason == "output_limit" || capture.exceededLimit()
                if let stopRequestedAt {
                    output["stop_seconds"] = ProcessInfo.processInfo.systemUptime - stopRequestedAt
                }
                var workloadExit = 0
                if stopReason == nil {
                    let result = try diagnosticResult(capture.transcript())
                    output["diagnostic"] = result
                    workloadExit = result["exit_code"] as? Int ?? 1
                } else if !capture.exceededLimit() {
                    output["workload_started"] = try capture.transcript().contains("CONTINUUM_WORKLOAD_RUNNING")
                }
                try report(output)
                switch stopReason {
                case "cancelled": exit(130)
                case "timeout": exit(124)
                case "output_limit": exit(125)
                default: exit(workloadExit == 0 ? 0 : 1)
                }
            } catch {
                FileHandle.standardError.write(Data("Guest stopped without a verified diagnostic result.\n".utf8))
                exit(1)
            }
        } else if capture.exceededLimit() {
            stop("output_limit")
        } else if elapsed >= cutoff {
            stop("timeout")
        }
        if stopReason != nil, vm.canStop {
            vm.stop { _ in /* the timer verifies the final VM state */ }
        }
        if elapsed >= cutoff + 3 || (stopRequestedAt.map { ProcessInfo.processInfo.systemUptime - $0 >= 3 } ?? false) {
            FileHandle.standardError.write(Data("Guest diagnostic deadline exceeded; shutdown is unverified.\n".utf8))
            _exit(124)
        }
    }
    timer.resume()
    vm.start { result in
        if case .failure(let error) = result {
            let failure = error as NSError
            FileHandle.standardError.write(Data("Guest diagnostic failed to start (\(failure.domain):\(failure.code)).\n".utf8))
            exit(1)
        }
        bootedAt = ProcessInfo.processInfo.systemUptime
    }
    RunLoop.main.run()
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
    let fixture = args.count == 5 ? ["verify-guest": "tests", "verify-guest-timeout": "timeout",
                                     "verify-guest-output-limit": "output", "verify-guest-nonzero": "nonzero"][args[0]] : nil
    let verify = fixture != nil
    guard validating || smoke || verify else {
        throw PreflightError(message: "Use probe, validate <kernel> <initramfs>, or boot-smoke/verify-guest with the kernel, initramfs and their two SHA-256 hashes.")
    }
    let kernel = try localRegularFile(args[1])
    let initramfs = try localRegularFile(args[2])
    if smoke || verify {
        guard try fingerprint(kernel) == args[3].lowercased(),
              try fingerprint(initramfs) == args[4].lowercased() else {
            throw PreflightError(message: "Boot artifacts did not match the expected SHA-256 values.")
        }
    }
    let boot = VZLinuxBootLoader(kernelURL: kernel)
    boot.initialRamdiskURL = initramfs
    let console = Pipe()
    if verify {
        let attachment = VZFileHandleSerialPortAttachment(fileHandleForReading: nil, fileHandleForWriting: console.fileHandleForWriting)
        let serial = VZVirtioConsoleDeviceSerialPortConfiguration()
        serial.attachment = attachment
        config.serialPorts = [serial]
        evidence["serial_ports"] = 1
    }
    boot.commandLine = fixture.map { "console=hvc0 rdinit=/init panic=1 loglevel=3 continuum.fixture=\($0)" } ?? "panic=1"
    config.bootLoader = boot
    do {
        try config.validate()
    } catch {
        // The native reason can include the absolute path of an input artifact.
        throw PreflightError(message: "Virtualization rejected the configuration. Check boot artifacts and the signing entitlement.")
    }
    evidence["configuration_validated"] = true
    if smoke { bootSmoke(config, evidence: evidence) }
    if let fixture { verifyGuest(config, evidence: evidence, console: console, fixture: fixture) }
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

import AVFoundation
import CoreAudio
import AudioToolbox
import Foundation

let outputLock = NSLock()

func emit(_ kind: String, _ value: [String: Any] = [:]) {
    var event = value
    event["type"] = kind
    guard var json = try? JSONSerialization.data(withJSONObject: event) else { exit(3) }
    json.append(10)
    outputLock.lock()
    defer { outputLock.unlock() }
    FileHandle.standardOutput.write(json)
}

func fail(_ code: String) -> Never {
    emit("error", ["code": code])
    exit(2)
}

struct Request: Decodable {
    var device: String?
    var voice: String?
    var text: String?
    var rate: Double?
    var volume: Double?
    var pitch: Double?
}

func devices() -> [(id: AudioDeviceID, uid: String, name: String)] {
    var address = AudioObjectPropertyAddress(mSelector: kAudioHardwarePropertyDevices,
        mScope: kAudioObjectPropertyScopeGlobal, mElement: kAudioObjectPropertyElementMain)
    var size: UInt32 = 0
    let system = AudioObjectID(kAudioObjectSystemObject)
    guard AudioObjectGetPropertyDataSize(system, &address, 0, nil, &size) == noErr,
          size >= 4, size <= 4096 else { return [] }
    var ids = [AudioDeviceID](repeating: 0, count: Int(size) / MemoryLayout<AudioDeviceID>.size)
    let status = ids.withUnsafeMutableBytes { bytes in
        AudioObjectGetPropertyData(system, &address, 0, nil, &size, bytes.baseAddress!)
    }
    guard status == noErr else { return [] }
    return ids.compactMap { id in
        var streams = AudioObjectPropertyAddress(mSelector: kAudioDevicePropertyStreams,
            mScope: kAudioDevicePropertyScopeInput, mElement: kAudioObjectPropertyElementMain)
        var streamSize: UInt32 = 0
        guard AudioObjectGetPropertyDataSize(id, &streams, 0, nil, &streamSize) == noErr,
              streamSize > 0,
              let uid = stringProperty(id, kAudioDevicePropertyDeviceUID),
              let name = stringProperty(id, kAudioObjectPropertyName) else { return nil }
        return (id, uid, name)
    }
}

func stringProperty(_ id: AudioObjectID, _ selector: AudioObjectPropertySelector) -> String? {
    var address = AudioObjectPropertyAddress(mSelector: selector,
        mScope: kAudioObjectPropertyScopeGlobal, mElement: kAudioObjectPropertyElementMain)
    var field: Unmanaged<CFString>?
    var size = UInt32(MemoryLayout.size(ofValue: field))
    guard AudioObjectGetPropertyData(id, &address, 0, nil, &size, &field) == noErr else { return nil }
    return field.map { $0.takeRetainedValue() as String }
}

func permission() -> String {
    switch AVCaptureDevice.authorizationStatus(for: .audio) {
    case .authorized: return "authorized"
    case .notDetermined: return "undetermined"
    case .denied: return "denied"
    case .restricted: return "restricted"
    @unknown default: return "unavailable"
    }
}

func defaultInputDevice() -> AudioDeviceID? {
    var address = AudioObjectPropertyAddress(mSelector: kAudioHardwarePropertyDefaultInputDevice,
        mScope: kAudioObjectPropertyScopeGlobal, mElement: kAudioObjectPropertyElementMain)
    var device = AudioDeviceID(0)
    var size = UInt32(MemoryLayout<AudioDeviceID>.size)
    let status = AudioObjectGetPropertyData(AudioObjectID(kAudioObjectSystemObject), &address, 0, nil, &size, &device)
    return status == noErr && device != 0 ? device : nil
}

// Only the built-in compact voices qualified for local synthesis are offered.
let supportedVoices = ["com.apple.voice.compact.en-US.Samantha", "com.apple.voice.compact.es-ES.Monica"]

func voices() -> [AVSpeechSynthesisVoice] {
    AVSpeechSynthesisVoice.speechVoices().filter { supportedVoices.contains($0.identifier) }
}

final class Capture {
    let engine = AVAudioEngine()

    func start(device: String?) {
        guard !devices().isEmpty else { fail("device_unavailable") }
        let input = engine.inputNode
        if let device {
            guard var id = devices().first(where: { $0.uid == device })?.id,
                  let unit = input.audioUnit,
                  AudioUnitSetProperty(unit, kAudioOutputUnitProperty_CurrentDevice, kAudioUnitScope_Global, 0,
                      &id, UInt32(MemoryLayout.size(ofValue: id))) == noErr else { fail("device_unavailable") }
        }
        let format = input.outputFormat(forBus: 0)
        guard format.channelCount > 0, format.sampleRate >= 8_000,
              let mono = AVAudioFormat(commonFormat: .pcmFormatInt16, sampleRate: 16_000,
                                      channels: 1, interleaved: false),
              let converter = AVAudioConverter(from: format, to: mono) else { fail("device_unavailable") }
        input.installTap(onBus: 0, bufferSize: 1024, format: format) { buffer, _ in
            let frames = AVAudioFrameCount(ceil(Double(buffer.frameLength) * 16_000 / format.sampleRate)) + 8
            guard frames <= 8192, let result = AVAudioPCMBuffer(pcmFormat: mono, frameCapacity: frames) else { return }
            var offered = false
            var error: NSError?
            let status = converter.convert(to: result, error: &error) { _, out in
                if offered {
                    out.pointee = .noDataNow
                    return nil
                }
                offered = true
                out.pointee = .haveData
                return buffer
            }
            guard status != .error, result.frameLength > 0,
                  let samples = result.int16ChannelData?.pointee else { return }
            let bytes = Data(bytes: samples, count: Int(result.frameLength) * 2)
            emit("samples", ["pcm": bytes.base64EncodedString()])
        }
        do {
            try engine.start()
        } catch {
            fail("device_unavailable")
        }
        emit("listening")
        NotificationCenter.default.addObserver(forName: .AVAudioEngineConfigurationChange,
            object: engine, queue: .main) { _ in fail("device_changed") }
    }
}

final class Speech: NSObject, AVSpeechSynthesizerDelegate, @unchecked Sendable {
    let synthesizer = AVSpeechSynthesizer()

    func play(_ utterance: AVSpeechUtterance) {
        synthesizer.delegate = self
        synthesizer.speak(utterance)
    }

    func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didStart utterance: AVSpeechUtterance) {
        emit("speaking")
    }

    func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didFinish utterance: AVSpeechUtterance) {
        emit("finished")
        exit(0)
    }

    func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didCancel utterance: AVSpeechUtterance) {
        fail("playback_interrupted")
    }

    func probe(_ utterance: AVSpeechUtterance) {
        var frames = 0
        var rate = 0.0
        var peak = 0.0
        synthesizer.write(utterance) { buffer in
            guard let pcm = buffer as? AVAudioPCMBuffer else { fail("synthesis_invalid") }
            if pcm.frameLength == 0 {
                guard frames > 0 && rate > 0 else { fail("synthesis_empty") }
                emit("probe", ["frames": frames, "sample_rate": rate, "peak": peak])
                exit(0)
            }
            frames += Int(pcm.frameLength)
            rate = pcm.format.sampleRate
            if frames > 2_000_000 { fail("synthesis_limit") }
            let count = Int(pcm.frameLength)
            if let channel = pcm.floatChannelData?.pointee {
                for idx in 0..<count { peak = max(peak, abs(Double(channel[idx]))) }
            } else if let channel = pcm.int16ChannelData?.pointee {
                for idx in 0..<count { peak = max(peak, abs(Double(channel[idx])) / 32768) }
            } else if let channel = pcm.int32ChannelData?.pointee {
                for idx in 0..<count { peak = max(peak, abs(Double(channel[idx])) / 2147483648) }
            } else {
                fail("synthesis_invalid")
            }
        }
    }
}

@main struct AudioWorker {
    static func main() {
        // A stalled consent dialog or pipe cannot keep an audio helper alive
        // after Continuum (or an isolated validation harness) has exited.
        let owner = getppid()
        guard owner > 1 else { exit(2) }
        let lifetime = DispatchSource.makeProcessSource(identifier: owner, eventMask: .exit, queue: .global())
        lifetime.setEventHandler { _exit(2) }
        lifetime.resume()
        defer { lifetime.cancel() }
        guard getppid() == owner else { exit(2) }

        let mode = CommandLine.arguments.dropFirst().first
        if mode == "inventory" {
            let defaultDevice = defaultInputDevice()
            emit("inventory", ["permission": permission(),
                "devices": devices().map { device -> [String: Any] in
                    ["id": device.uid, "name": device.name, "is_default": device.id == defaultDevice]
                },
                "voices": voices().map { ["id": $0.identifier, "name": $0.name, "language": $0.language] }])
            return
        }
        let bytes = FileHandle.standardInput.readDataToEndOfFile()
        guard bytes.count <= 8192, let request = try? JSONDecoder().decode(Request.self, from: bytes) else {
            fail("protocol")
        }
        if mode == "capture" {
            let capture = Capture()
            switch permission() {
            case "authorized": capture.start(device: request.device)
            case "undetermined":
                emit("requesting_permission")
                AVCaptureDevice.requestAccess(for: .audio) { granted in
                    DispatchQueue.main.async {
                        if granted { capture.start(device: request.device) }
                        else { fail("permission_denied") }
                    }
                }
            default: fail("permission_denied")
            }
            withExtendedLifetime(capture) { RunLoop.main.run() }
        } else if mode == "speak" || mode == "probe" {
            guard let voiceID = request.voice, supportedVoices.contains(voiceID),
                  let voice = voices().first(where: { $0.identifier == voiceID }),
                  let text = request.text, !text.isEmpty, text.utf8.count <= 1800,
                  let rate = request.rate, (0.75...1.35).contains(rate),
                  let volume = request.volume, (0...1).contains(volume),
                  let pitch = request.pitch, (0.8...1.2).contains(pitch) else { fail("voice_unavailable") }
            let utterance = AVSpeechUtterance(string: text)
            utterance.voice = voice
            utterance.rate = AVSpeechUtteranceDefaultSpeechRate * Float(rate)
            utterance.volume = Float(volume)
            utterance.pitchMultiplier = Float(pitch)
            let speech = Speech()
            if mode == "probe" { speech.probe(utterance) } else { speech.play(utterance) }
            withExtendedLifetime(speech) { RunLoop.main.run() }
        } else {
            fail("protocol")
        }
    }
}

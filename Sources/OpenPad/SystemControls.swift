import AppKit
import CoreAudio
import CoreGraphics
import Foundation

enum SystemControls {
    static func volume() -> Float {
        var address = defaultOutputAddress(selector: kAudioDevicePropertyVolumeScalar)
        var volume = Float(0)
        var size = UInt32(MemoryLayout<Float>.size)
        let device = defaultOutputDevice()
        guard device != 0 else { return 0 }
        AudioObjectGetPropertyData(device, &address, 0, nil, &size, &volume)
        return volume
    }

    static func setVolume(_ value: Float) {
        var address = defaultOutputAddress(selector: kAudioDevicePropertyVolumeScalar)
        var volume = max(0, min(1, value))
        let device = defaultOutputDevice()
        guard device != 0 else { return }
        AudioObjectSetPropertyData(device, &address, 0, nil, UInt32(MemoryLayout<Float>.size), &volume)
    }

    static func nudgeVolume(_ delta: Float) {
        setVolume(volume() + delta)
    }

    static func isMuted() -> Bool {
        var address = AudioObjectPropertyAddress(
            mSelector: kAudioDevicePropertyMute,
            mScope: kAudioDevicePropertyScopeOutput,
            mElement: kAudioObjectPropertyElementMain
        )
        var muted: UInt32 = 0
        var size = UInt32(MemoryLayout<UInt32>.size)
        let device = defaultOutputDevice()
        guard device != 0 else { return false }
        AudioObjectGetPropertyData(device, &address, 0, nil, &size, &muted)
        return muted != 0
    }

    static func setMuted(_ muted: Bool) {
        var address = AudioObjectPropertyAddress(
            mSelector: kAudioDevicePropertyMute,
            mScope: kAudioDevicePropertyScopeOutput,
            mElement: kAudioObjectPropertyElementMain
        )
        var value: UInt32 = muted ? 1 : 0
        let device = defaultOutputDevice()
        guard device != 0 else { return }
        AudioObjectSetPropertyData(device, &address, 0, nil, UInt32(MemoryLayout<UInt32>.size), &value)
    }

    static func toggleMute() {
        setMuted(!isMuted())
    }

    static func brightness() -> Float {
        DisplayServicesBridge.shared.getBrightness() ?? 0.5
    }

    static func setBrightness(_ value: Float) {
        if DisplayServicesBridge.shared.setBrightness(value) != true {
            postMediaKey(value > brightness() ? NX_KEYTYPE_BRIGHTNESS_UP : NX_KEYTYPE_BRIGHTNESS_DOWN)
        }
    }

    static func nudgeBrightness(_ delta: Float) {
        setBrightness(brightness() + delta)
    }

    static func nudgeKeyboardBrightness(_ up: Bool) {
        postMediaKey(up ? NX_KEYTYPE_ILLUMINATION_UP : NX_KEYTYPE_ILLUMINATION_DOWN)
    }

    static func playPause() { postMediaKey(NX_KEYTYPE_PLAY) }
    static func nextTrack() { postMediaKey(NX_KEYTYPE_NEXT) }
    static func previousTrack() { postMediaKey(NX_KEYTYPE_PREVIOUS) }

    static func postMediaKey(_ key: Int32) {
        func post(_ down: Bool) {
            let flags = NSEvent.ModifierFlags(rawValue: down ? 0xA00 : 0xB00)
            let data1 = Int((key << 16) | ((down ? 0xA : 0xB) << 8))
            guard let event = NSEvent.otherEvent(
                with: .systemDefined,
                location: .zero,
                modifierFlags: flags,
                timestamp: 0,
                windowNumber: 0,
                context: nil,
                subtype: 8,
                data1: data1,
                data2: -1
            ) else { return }
            event.cgEvent?.post(tap: .cghidEventTap)
        }
        post(true)
        post(false)
    }

    private static func defaultOutputDevice() -> AudioDeviceID {
        var address = AudioObjectPropertyAddress(
            mSelector: kAudioHardwarePropertyDefaultOutputDevice,
            mScope: kAudioObjectPropertyScopeGlobal,
            mElement: kAudioObjectPropertyElementMain
        )
        var device = AudioDeviceID(0)
        var size = UInt32(MemoryLayout<AudioDeviceID>.size)
        AudioObjectGetPropertyData(AudioObjectID(kAudioObjectSystemObject), &address, 0, nil, &size, &device)
        return device
    }

    private static func defaultOutputAddress(selector: AudioObjectPropertySelector) -> AudioObjectPropertyAddress {
        AudioObjectPropertyAddress(
            mSelector: selector,
            mScope: kAudioDevicePropertyScopeOutput,
            mElement: kAudioObjectPropertyElementMain
        )
    }
}

private let NX_KEYTYPE_BRIGHTNESS_UP: Int32 = 2
private let NX_KEYTYPE_BRIGHTNESS_DOWN: Int32 = 3
private let NX_KEYTYPE_PLAY: Int32 = 16
private let NX_KEYTYPE_NEXT: Int32 = 17
private let NX_KEYTYPE_PREVIOUS: Int32 = 18
private let NX_KEYTYPE_ILLUMINATION_UP: Int32 = 21
private let NX_KEYTYPE_ILLUMINATION_DOWN: Int32 = 22

private final class DisplayServicesBridge {
    static let shared = DisplayServicesBridge()

    private typealias GetFn = @convention(c) (CGDirectDisplayID, UnsafeMutablePointer<Float>) -> Int32
    private typealias SetFn = @convention(c) (CGDirectDisplayID, Float) -> Int32

    private let getFn: GetFn?
    private let setFn: SetFn?

    private init() {
        let path = "/System/Library/PrivateFrameworks/DisplayServices.framework/DisplayServices"
        guard let handle = dlopen(path, RTLD_NOW) else {
            getFn = nil
            setFn = nil
            return
        }
        getFn = dlsym(handle, "DisplayServicesGetBrightness").map { unsafeBitCast($0, to: GetFn.self) }
        setFn = dlsym(handle, "DisplayServicesSetBrightness").map { unsafeBitCast($0, to: SetFn.self) }
    }

    func getBrightness() -> Float? {
        guard let getFn else { return nil }
        var value: Float = 0
        let status = getFn(CGMainDisplayID(), &value)
        return status == 0 ? value : nil
    }

    func setBrightness(_ value: Float) -> Bool {
        guard let setFn else { return false }
        return setFn(CGMainDisplayID(), max(0, min(1, value))) == 0
    }
}

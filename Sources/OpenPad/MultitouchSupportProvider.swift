import Foundation
import OpenPadCore

/// Loads Apple's private MultitouchSupport framework at runtime and publishes
/// normalized finger frames for both built-in MacBook trackpads and Magic Trackpads.
final class MultitouchSupportProvider: TrackpadInputProvider {
    var onFrame: ((TrackpadFrame) -> Void)?

    private var library: MultitouchLibrary?
    private var devices: [MTDeviceRef] = []
    private var retainedList: CFArray?
    private let queue = DispatchQueue(label: "app.openpad.multitouch")

    func start() throws {
        guard library == nil else { return }
        guard let loaded = MultitouchLibrary.load() else {
            throw MultitouchError.frameworkUnavailable
        }
        library = loaded
        MultitouchSupportProvider.active = self

        if let createList = loaded.createList, let raw = createList() {
            let list = unsafeBitCast(raw, to: CFArray.self)
            retainedList = list
            let count = CFArrayGetCount(list)
            for index in 0..<count {
                if let value = CFArrayGetValueAtIndex(list, index) {
                    devices.append(UnsafeMutableRawPointer(mutating: value))
                }
            }
        } else if let createDefault = loaded.createDefault, let device = createDefault() {
            devices = [device]
        }

        guard !devices.isEmpty else {
            throw MultitouchError.noDevices
        }

        for device in devices {
            loaded.register(device, MultitouchSupportProvider.contactCallback)
            loaded.start(device, 0)
        }
    }

    func stop() {
        guard let library else { return }
        for device in devices {
            library.unregister?(device, MultitouchSupportProvider.contactCallback)
            library.stop?(device)
        }
        devices.removeAll()
        retainedList = nil
        self.library = nil
        if MultitouchSupportProvider.active === self {
            MultitouchSupportProvider.active = nil
        }
    }

    private func handle(touches: UnsafeMutableRawPointer?, count: Int, timestamp: Double) {
        var parsed: [TrackpadTouch] = []
        if let touches, count > 0 {
            let buffer = touches.bindMemory(to: MTTouch.self, capacity: count)
            for index in 0..<count {
                let touch = buffer[index]
                let touching = touch.state == 3 || touch.state == 4
                parsed.append(
                    TrackpadTouch(
                        id: Int(touch.identifier),
                        x: Double(touch.normalized.position.x),
                        y: Double(touch.normalized.position.y),
                        size: Double(touch.size),
                        isTouching: touching
                    )
                )
            }
        }
        let frame = TrackpadFrame(timestamp: timestamp, touches: parsed)
        queue.async { [weak self] in
            self?.onFrame?(frame)
        }
    }

    private static weak var active: MultitouchSupportProvider?

    private static let contactCallback: MTContactCallback = { _, touches, count, timestamp, _ in
        MultitouchSupportProvider.active?.handle(touches: touches, count: Int(count), timestamp: timestamp)
        return 0
    }
}

enum MultitouchError: Error {
    case frameworkUnavailable
    case noDevices
}

private struct MTPoint {
    var x: Float
    var y: Float
}

private struct MTVector {
    var position: MTPoint
    var velocity: MTPoint
}

private struct MTTouch {
    var frame: Int32
    var timestamp: Double
    var identifier: Int32
    var state: Int32
    var fingerID: Int32
    var handID: Int32
    var normalized: MTVector
    var size: Float
    var zero1: Int32
    var angle: Float
    var majorAxis: Float
    var minorAxis: Float
    var absolute: MTVector
    var zero2a: Int32
    var zero2b: Int32
    var density: Float
}

private typealias MTDeviceRef = UnsafeMutableRawPointer
private typealias MTContactCallback = @convention(c) (
    MTDeviceRef?,
    UnsafeMutableRawPointer?,
    Int32,
    Double,
    Int32
) -> Int32

private struct MultitouchLibrary {
    typealias CreateListFn = @convention(c) () -> UnsafeMutableRawPointer?
    typealias CreateDefaultFn = @convention(c) () -> MTDeviceRef?
    typealias RegisterFn = @convention(c) (MTDeviceRef, MTContactCallback) -> Void
    typealias UnregisterFn = @convention(c) (MTDeviceRef, MTContactCallback) -> Void
    typealias StartFn = @convention(c) (MTDeviceRef, Int32) -> Void
    typealias StopFn = @convention(c) (MTDeviceRef) -> Void

    var createList: CreateListFn?
    var createDefault: CreateDefaultFn?
    var register: RegisterFn
    var unregister: UnregisterFn?
    var start: StartFn
    var stop: StopFn?

    static func load() -> MultitouchLibrary? {
        let paths = [
            "/System/Library/PrivateFrameworks/MultitouchSupport.framework/MultitouchSupport",
            "/System/Library/PrivateFrameworks/MultitouchSupport.framework/Versions/A/MultitouchSupport"
        ]
        var handle: UnsafeMutableRawPointer?
        for path in paths {
            handle = dlopen(path, RTLD_NOW)
            if handle != nil { break }
        }
        guard let handle else { return nil }
        guard
            let registerSymbol = dlsym(handle, "MTRegisterContactFrameCallback"),
            let startSymbol = dlsym(handle, "MTDeviceStart")
        else {
            return nil
        }
        return MultitouchLibrary(
            createList: dlsym(handle, "MTDeviceCreateList").map { unsafeBitCast($0, to: CreateListFn.self) },
            createDefault: dlsym(handle, "MTDeviceCreateDefault").map { unsafeBitCast($0, to: CreateDefaultFn.self) },
            register: unsafeBitCast(registerSymbol, to: RegisterFn.self),
            unregister: dlsym(handle, "MTUnregisterContactFrameCallback").map { unsafeBitCast($0, to: UnregisterFn.self) },
            start: unsafeBitCast(startSymbol, to: StartFn.self),
            stop: dlsym(handle, "MTDeviceStop").map { unsafeBitCast($0, to: StopFn.self) }
        )
    }
}

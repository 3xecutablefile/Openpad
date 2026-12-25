import Foundation

/// One finger contact on the trackpad, in normalized 0...1 coordinates.
public struct TrackpadTouch: Hashable, Sendable {
    public var id: Int
    public var x: Double
    public var y: Double
    public var size: Double
    public var isTouching: Bool

    public init(id: Int, x: Double, y: Double, size: Double = 0.4, isTouching: Bool = true) {
        self.id = id
        self.x = x
        self.y = y
        self.size = size
        self.isTouching = isTouching
    }

    public var point: PadPoint { PadPoint(x: x, y: y) }
}

/// A single multitouch frame from any trackpad source.
public struct TrackpadFrame: Hashable, Sendable {
    public var timestamp: TimeInterval
    public var touches: [TrackpadTouch]

    public init(timestamp: TimeInterval = 0, touches: [TrackpadTouch]) {
        self.timestamp = timestamp
        self.touches = touches
    }

    public var touching: [TrackpadTouch] {
        touches.filter(\.isTouching)
    }
}

/// Abstraction over raw trackpad hardware so the zone engine can be unit-tested
/// without a physical MacBook or Magic Trackpad.
public protocol TrackpadInputProvider: AnyObject {
    var onFrame: ((TrackpadFrame) -> Void)? { get set }
    func start() throws
    func stop()
}

/// In-memory provider used by tests and the Settings live-test pad.
public final class MockTrackpadInputProvider: TrackpadInputProvider {
    public var onFrame: ((TrackpadFrame) -> Void)?
    public private(set) var isRunning = false
    public private(set) var emittedFrames: [TrackpadFrame] = []

    public init() {}

    public func start() throws {
        isRunning = true
    }

    public func stop() {
        isRunning = false
    }

    public func emit(_ frame: TrackpadFrame) {
        emittedFrames.append(frame)
        onFrame?(frame)
    }

    public func emitTouches(_ touches: [TrackpadTouch], timestamp: TimeInterval = 0) {
        emit(TrackpadFrame(timestamp: timestamp, touches: touches))
    }
}

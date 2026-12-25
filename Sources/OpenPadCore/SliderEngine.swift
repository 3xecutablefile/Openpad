import Foundation

public struct SliderConfiguration: Hashable, Codable, Sendable {
    public var stepSize: Double
    public var invert: Bool

    public init(stepSize: Double = 0.04, invert: Bool = false) {
        self.stepSize = max(stepSize, 0.005)
        self.invert = invert
    }
}

public struct SliderUpdate: Hashable, Sendable {
    public var steps: Int
    public var level: Double
    public var didTick: Bool

    public init(steps: Int, level: Double, didTick: Bool) {
        self.steps = steps
        self.level = level
        self.didTick = didTick
    }
}

/// Quantizes continuous finger travel along an edge into discrete steps.
public struct SliderEngine: Sendable {
    public var configuration: SliderConfiguration
    private var lastQuantized: Double?
    private var origin: Double?

    public init(configuration: SliderConfiguration = SliderConfiguration()) {
        self.configuration = configuration
    }

    public mutating func begin(at position: Double) {
        let raw = configuration.invert ? (1 - position) : position
        origin = raw
        lastQuantized = quantized(raw)
    }

    public mutating func update(position: Double) -> SliderUpdate {
        let raw = configuration.invert ? (1 - position) : position
        let current = quantized(raw)
        guard let previous = lastQuantized else {
            begin(at: position)
            return SliderUpdate(steps: 0, level: GeometryMath.clamp(raw), didTick: false)
        }
        let deltaSteps = Int(((current - previous) / configuration.stepSize).rounded())
        if deltaSteps != 0 {
            lastQuantized = current
        }
        return SliderUpdate(
            steps: deltaSteps,
            level: GeometryMath.clamp(raw),
            didTick: deltaSteps != 0
        )
    }

    public mutating func end() {
        lastQuantized = nil
        origin = nil
    }

    public var isActive: Bool { lastQuantized != nil }

    private func quantized(_ position: Double) -> Double {
        let clamped = GeometryMath.clamp(position)
        let steps = (clamped / configuration.stepSize).rounded()
        return steps * configuration.stepSize
    }
}

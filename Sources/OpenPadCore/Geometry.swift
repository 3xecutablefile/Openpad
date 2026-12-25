import Foundation

/// A point in normalized trackpad space: x grows to the right, y grows toward the top.
public struct PadPoint: Hashable, Codable, Sendable {
    public var x: Double
    public var y: Double

    public init(x: Double, y: Double) {
        self.x = x
        self.y = y
    }

    public func distance(to other: PadPoint) -> Double {
        let dx = other.x - x
        let dy = other.y - y
        return (dx * dx + dy * dy).squareRoot()
    }

    public func applying(dx: Double, dy: Double) -> PadPoint {
        PadPoint(
            x: GeometryMath.clamp(x + dx),
            y: GeometryMath.clamp(y + dy)
        )
    }
}

public struct PadRect: Hashable, Codable, Sendable {
    public var x: Double
    public var y: Double
    public var width: Double
    public var height: Double

    public init(x: Double, y: Double, width: Double, height: Double) {
        self.x = x
        self.y = y
        self.width = width
        self.height = height
    }

    public var minX: Double { x }
    public var maxX: Double { x + width }
    public var minY: Double { y }
    public var maxY: Double { y + height }

    public func contains(_ point: PadPoint) -> Bool {
        point.x >= minX && point.x <= maxX && point.y >= minY && point.y <= maxY
    }
}

enum GeometryMath {
    static func clamp(_ value: Double, min minValue: Double = 0, max maxValue: Double = 1) -> Double {
        Swift.min(Swift.max(value, minValue), maxValue)
    }

    static func pathLength(_ points: [PadPoint]) -> Double {
        guard points.count > 1 else { return 0 }
        var length = 0.0
        for index in 1..<points.count {
            length += points[index - 1].distance(to: points[index])
        }
        return length
    }
}

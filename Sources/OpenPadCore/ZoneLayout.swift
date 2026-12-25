import Foundation

public enum PadZone: String, Codable, CaseIterable, Sendable, Identifiable {
    case leftEdge
    case rightEdge
    case bottomEdge
    case topButtons
    case middleDraw
    case none

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .leftEdge: return "Left Edge"
        case .rightEdge: return "Right Edge"
        case .bottomEdge: return "Bottom Edge"
        case .topButtons: return "Top Buttons"
        case .middleDraw: return "Draw Pad"
        case .none: return "None"
        }
    }
}

public struct ZoneMetrics: Hashable, Codable, Sendable {
    public var edgeWidth: Double
    public var topHeight: Double
    public var bottomHeight: Double

    public init(edgeWidth: Double = 0.12, topHeight: Double = 0.18, bottomHeight: Double = 0.12) {
        self.edgeWidth = edgeWidth
        self.topHeight = topHeight
        self.bottomHeight = bottomHeight
    }
}

public struct ZoneEnablement: Hashable, Codable, Sendable {
    public var leftEdge: Bool
    public var rightEdge: Bool
    public var bottomEdge: Bool
    public var topButtons: Bool
    public var middleDraw: Bool

    public init(
        leftEdge: Bool = true,
        rightEdge: Bool = true,
        bottomEdge: Bool = false,
        topButtons: Bool = true,
        middleDraw: Bool = true
    ) {
        self.leftEdge = leftEdge
        self.rightEdge = rightEdge
        self.bottomEdge = bottomEdge
        self.topButtons = topButtons
        self.middleDraw = middleDraw
    }

    public func isEnabled(_ zone: PadZone) -> Bool {
        switch zone {
        case .leftEdge: return leftEdge
        case .rightEdge: return rightEdge
        case .bottomEdge: return bottomEdge
        case .topButtons: return topButtons
        case .middleDraw: return middleDraw
        case .none: return false
        }
    }
}

public enum ZoneHitTester {
    public static let defaultHysteresis: Double = 0.028

    /// Classify a normalized point. Top and bottom bars win over the side edges
    /// so the corners belong to the horizontal strips.
    public static func zone(
        at point: PadPoint,
        metrics: ZoneMetrics = ZoneMetrics(),
        enabled: ZoneEnablement = ZoneEnablement(),
        previous: PadZone = .none,
        hysteresis: Double = 0
    ) -> PadZone {
        let raw = classify(point, metrics: metrics, enabled: enabled)
        guard hysteresis > 0, previous != .none, previous != raw else { return raw }
        if contains(point, zone: previous, metrics: metrics, enabled: enabled, expansion: hysteresis) {
            return previous
        }
        return raw
    }

    private static func classify(
        _ point: PadPoint,
        metrics: ZoneMetrics,
        enabled: ZoneEnablement
    ) -> PadZone {
        let x = GeometryMath.clamp(point.x)
        let y = GeometryMath.clamp(point.y)

        if y >= 1 - metrics.topHeight {
            return enabled.topButtons ? .topButtons : .none
        }
        if y <= metrics.bottomHeight {
            if enabled.bottomEdge {
                return .bottomEdge
            }
            // Disabled bottom strip behaves like a normal trackpad, even at the corners.
            if x <= metrics.edgeWidth || x >= 1 - metrics.edgeWidth {
                return .none
            }
            return enabled.middleDraw ? .middleDraw : .none
        }
        if x <= metrics.edgeWidth {
            return enabled.leftEdge ? .leftEdge : .none
        }
        if x >= 1 - metrics.edgeWidth {
            return enabled.rightEdge ? .rightEdge : .none
        }
        return enabled.middleDraw ? .middleDraw : .none
    }

    private static func contains(
        _ point: PadPoint,
        zone: PadZone,
        metrics: ZoneMetrics,
        enabled: ZoneEnablement,
        expansion: Double
    ) -> Bool {
        guard enabled.isEnabled(zone) else { return false }
        let x = GeometryMath.clamp(point.x)
        let y = GeometryMath.clamp(point.y)
        let edge = metrics.edgeWidth + expansion
        let top = metrics.topHeight + expansion
        let bottom = metrics.bottomHeight + expansion

        switch zone {
        case .topButtons:
            return y >= 1 - top
        case .bottomEdge:
            return y <= bottom
        case .leftEdge:
            return x <= edge && y < 1 - metrics.topHeight + expansion && y > metrics.bottomHeight - expansion
        case .rightEdge:
            return x >= 1 - edge && y < 1 - metrics.topHeight + expansion && y > metrics.bottomHeight - expansion
        case .middleDraw:
            let inTop = y >= 1 - metrics.topHeight + expansion
            let inBottom = enabled.bottomEdge ? y <= metrics.bottomHeight - expansion : false
            let inLeft = x <= metrics.edgeWidth - expansion
            let inRight = x >= 1 - metrics.edgeWidth + expansion
            return !inTop && !inBottom && !inLeft && !inRight
        case .none:
            return false
        }
    }
}

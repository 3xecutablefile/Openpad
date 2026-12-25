import Foundation

public struct PadButton: Hashable, Codable, Sendable, Identifiable {
    public var id: UUID
    public var label: String
    public var action: PadAction
    public var relativeWidth: Double
    public var symbolName: String?
    public var tintHex: String?
    public var isEnabled: Bool

    private enum CodingKeys: String, CodingKey {
        case id, label, action, relativeWidth, symbolName, tintHex, isEnabled
    }

    public init(
        id: UUID = UUID(),
        label: String,
        action: PadAction,
        relativeWidth: Double = 1,
        symbolName: String? = nil,
        tintHex: String? = nil,
        isEnabled: Bool = true
    ) {
        self.id = id
        self.label = label
        self.action = action
        self.relativeWidth = max(relativeWidth, 0.05)
        self.symbolName = symbolName
        self.tintHex = tintHex
        self.isEnabled = isEnabled
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        id = try container.decode(UUID.self, forKey: .id)
        label = try container.decode(String.self, forKey: .label)
        action = try container.decode(PadAction.self, forKey: .action)
        relativeWidth = max(try container.decodeIfPresent(Double.self, forKey: .relativeWidth) ?? 1, 0.05)
        symbolName = try container.decodeIfPresent(String.self, forKey: .symbolName)
        tintHex = try container.decodeIfPresent(String.self, forKey: .tintHex)
        isEnabled = try container.decodeIfPresent(Bool.self, forKey: .isEnabled) ?? true
    }
}

public enum ButtonRow {
    public static let maximumButtons = 8

    public static func normalizedWidths(for buttons: [PadButton]) -> [Double] {
        guard !buttons.isEmpty else { return [] }
        if buttons.count <= 3 {
            let total = buttons.reduce(0) { $0 + $1.relativeWidth }
            guard total > 0 else {
                return Array(repeating: 1 / Double(buttons.count), count: buttons.count)
            }
            return buttons.map { $0.relativeWidth / total }
        }
        return Array(repeating: 1 / Double(buttons.count), count: buttons.count)
    }

    /// Visual slots along the top bar. A single button is centered at a
    /// comfortable width; two or more buttons fill the bar using hit-test widths.
    public static let singleButtonVisualWidth: Double = 0.36

    public static func visualSlots(for buttons: [PadButton]) -> [(start: Double, width: Double)] {
        guard !buttons.isEmpty else { return [] }
        if buttons.count == 1 {
            let width = singleButtonVisualWidth
            return [((1 - width) / 2, width)]
        }
        let widths = normalizedWidths(for: buttons)
        var start = 0.0
        return widths.map { width in
            let slot = (start, width)
            start += width
            return slot
        }
    }

    public static let defaultHysteresis: Double = 0.018

    public static func buttonIndex(
        atX x: Double,
        buttons: [PadButton],
        previous: Int? = nil,
        hysteresis: Double = 0
    ) -> Int? {
        guard !buttons.isEmpty else { return nil }
        let raw = classify(atX: x, buttons: buttons)
        guard hysteresis > 0, let previous, buttons.indices.contains(previous), previous != raw else {
            return raw
        }
        let clamped = GeometryMath.clamp(x)
        let widths = normalizedWidths(for: buttons)
        var start = 0.0
        for index in 0..<previous {
            start += widths[index]
        }
        let end = start + widths[previous]
        if clamped >= start - hysteresis && clamped <= end + hysteresis {
            return previous
        }
        return raw
    }

    private static func classify(atX x: Double, buttons: [PadButton]) -> Int? {
        guard !buttons.isEmpty else { return nil }
        let clamped = GeometryMath.clamp(x)
        let widths = normalizedWidths(for: buttons)
        var cursor = 0.0
        for (index, width) in widths.enumerated() {
            let next = cursor + width
            if clamped >= cursor && (clamped < next || index == widths.count - 1) {
                return index
            }
            cursor = next
        }
        return widths.count - 1
    }

    public static func button(atX x: Double, buttons: [PadButton]) -> PadButton? {
        guard let index = buttonIndex(atX: x, buttons: buttons) else { return nil }
        return buttons[index]
    }
}

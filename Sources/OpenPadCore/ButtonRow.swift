import Foundation

public struct PadButton: Hashable, Codable, Sendable, Identifiable {
    public var id: UUID
    public var label: String
    public var action: PadAction
    public var relativeWidth: Double

    public init(
        id: UUID = UUID(),
        label: String,
        action: PadAction,
        relativeWidth: Double = 1
    ) {
        self.id = id
        self.label = label
        self.action = action
        self.relativeWidth = max(relativeWidth, 0.05)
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

    public static func buttonIndex(atX x: Double, buttons: [PadButton]) -> Int? {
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

import Foundation

public struct HUDState: Hashable, Sendable {
    public var isVisible: Bool
    public var mode: HUDMode
    public var title: String
    public var subtitle: String
    public var sliderLevel: Double?
    public var hoveredButton: String?
    public var stroke: [PadPoint]
    public var matchedShape: String?
    public var finger: PadPoint?
    public var activeZone: PadZone
    public var layout: PadLayout?
    public var hoveredAction: String?
    public var hoveredSymbol: String?
    public var hoveredButtonIndex: Int?
    public var confirmationFlash: Bool

    public init(
        isVisible: Bool = false,
        mode: HUDMode = .minimal,
        title: String = "",
        subtitle: String = "",
        sliderLevel: Double? = nil,
        hoveredButton: String? = nil,
        stroke: [PadPoint] = [],
        matchedShape: String? = nil,
        finger: PadPoint? = nil,
        activeZone: PadZone = .none,
        layout: PadLayout? = nil,
        hoveredAction: String? = nil,
        hoveredSymbol: String? = nil,
        hoveredButtonIndex: Int? = nil,
        confirmationFlash: Bool = false
    ) {
        self.isVisible = isVisible
        self.mode = mode
        self.title = title
        self.subtitle = subtitle
        self.sliderLevel = sliderLevel
        self.hoveredButton = hoveredButton
        self.stroke = stroke
        self.matchedShape = matchedShape
        self.finger = finger
        self.activeZone = activeZone
        self.layout = layout
        self.hoveredAction = hoveredAction
        self.hoveredSymbol = hoveredSymbol
        self.hoveredButtonIndex = hoveredButtonIndex
        self.confirmationFlash = confirmationFlash
    }

    public static let hidden = HUDState()
}

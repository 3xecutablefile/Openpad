import Foundation

public struct SliderSlot: Hashable, Codable, Sendable {
    public var binding: SliderBinding
    public var configuration: SliderConfiguration

    public init(binding: SliderBinding, configuration: SliderConfiguration = SliderConfiguration()) {
        self.binding = binding
        self.configuration = configuration
    }
}

public struct PadLayout: Hashable, Codable, Sendable, Identifiable {
    public var id: UUID
    public var name: String
    public var presetIdentifier: String?
    public var zones: ZoneEnablement
    public var metrics: ZoneMetrics
    public var leftSlider: SliderSlot
    public var rightSlider: SliderSlot
    public var bottomSlider: SliderSlot
    public var buttons: [PadButton]
    public var shapes: [ShapeDefinition]

    public init(
        id: UUID = UUID(),
        name: String,
        presetIdentifier: String? = nil,
        zones: ZoneEnablement = ZoneEnablement(),
        metrics: ZoneMetrics = ZoneMetrics(),
        leftSlider: SliderSlot = SliderSlot(binding: .displayBrightness),
        rightSlider: SliderSlot = SliderSlot(binding: .volume),
        bottomSlider: SliderSlot = SliderSlot(binding: .none),
        buttons: [PadButton] = PadLayout.defaultButtons,
        shapes: [ShapeDefinition] = ShapeLibrary.builtInShapes()
    ) {
        self.id = id
        self.name = name
        self.presetIdentifier = presetIdentifier
        self.zones = zones
        self.metrics = metrics
        self.leftSlider = leftSlider
        self.rightSlider = rightSlider
        self.bottomSlider = bottomSlider
        self.buttons = Array(buttons.prefix(ButtonRow.maximumButtons))
        self.shapes = shapes
    }

    public static let defaultButtons: [PadButton] = [
        PadButton(label: "Previous", action: .previousTrack),
        PadButton(label: "Play/Pause", action: .playPause),
        PadButton(label: "Next", action: .nextTrack)
    ]

    public func slider(for zone: PadZone) -> SliderSlot? {
        switch zone {
        case .leftEdge: return leftSlider
        case .rightEdge: return rightSlider
        case .bottomEdge: return bottomSlider
        default: return nil
        }
    }
}

public struct AppLayoutRule: Hashable, Codable, Sendable, Identifiable {
    public var id: UUID
    public var bundleIdentifier: String
    public var appName: String
    public var layoutID: UUID

    public init(
        id: UUID = UUID(),
        bundleIdentifier: String,
        appName: String,
        layoutID: UUID
    ) {
        self.id = id
        self.bundleIdentifier = bundleIdentifier
        self.appName = appName
        self.layoutID = layoutID
    }
}

public enum HUDMode: String, Codable, CaseIterable, Sendable, Identifiable {
    case minimal
    case fullPad
    case off

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .minimal: return "Minimal Indicator"
        case .fullPad: return "Full Pad Overlay"
        case .off: return "Off"
        }
    }
}

public enum HUDPosition: String, Codable, CaseIterable, Sendable, Identifiable {
    case bottomCenter
    case nearCursor

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .bottomCenter: return "Bottom Center"
        case .nearCursor: return "Near Cursor"
        }
    }
}

public struct AppSettings: Hashable, Codable, Sendable {
    public var triggerKey: ModifierKey
    public var launchAtLogin: Bool
    public var hapticsEnabled: Bool
    public var hudMode: HUDMode
    public var hudPosition: HUDPosition
    public var paused: Bool
    public var recognitionThreshold: Double
    public var defaultLayoutID: UUID
    public var layouts: [PadLayout]
    public var appRules: [AppLayoutRule]
    public var globalShapes: [ShapeDefinition]
    public var triggerMode: TriggerMode
    public var closeWindowBehavior: CloseWindowBehavior
    public var hudOpacity: Double
    public var hudScale: Double
    public var customPresets: [CustomPreset]
    public var freezeCursorWhileActive: Bool

    private enum CodingKeys: String, CodingKey {
        case triggerKey, launchAtLogin, hapticsEnabled, hudMode, hudPosition, paused
        case recognitionThreshold, defaultLayoutID, layouts, appRules, globalShapes
        case triggerMode, closeWindowBehavior, hudOpacity, hudScale, customPresets
        case freezeCursorWhileActive
    }

    public init(
        triggerKey: ModifierKey = .rightOption,
        launchAtLogin: Bool = false,
        hapticsEnabled: Bool = true,
        hudMode: HUDMode = .fullPad,
        hudPosition: HUDPosition = .bottomCenter,
        paused: Bool = false,
        recognitionThreshold: Double = ShapeLibrary.defaultThreshold,
        defaultLayoutID: UUID,
        layouts: [PadLayout],
        appRules: [AppLayoutRule] = [],
        globalShapes: [ShapeDefinition] = ShapeLibrary.builtInShapes(),
        triggerMode: TriggerMode = .hold,
        closeWindowBehavior: CloseWindowBehavior = .keepInDock,
        hudOpacity: Double = 1,
        hudScale: Double = 1,
        customPresets: [CustomPreset] = [],
        freezeCursorWhileActive: Bool = true
    ) {
        self.triggerKey = triggerKey
        self.launchAtLogin = launchAtLogin
        self.hapticsEnabled = hapticsEnabled
        self.hudMode = hudMode
        self.hudPosition = hudPosition
        self.paused = paused
        self.recognitionThreshold = recognitionThreshold
        self.defaultLayoutID = defaultLayoutID
        self.layouts = layouts
        self.appRules = appRules
        self.globalShapes = globalShapes
        self.triggerMode = triggerMode
        self.closeWindowBehavior = closeWindowBehavior
        self.hudOpacity = min(max(hudOpacity, 0.2), 1)
        self.hudScale = min(max(hudScale, 0.7), 1.6)
        self.customPresets = customPresets
        self.freezeCursorWhileActive = freezeCursorWhileActive
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        triggerKey = try container.decodeIfPresent(ModifierKey.self, forKey: .triggerKey) ?? .rightOption
        launchAtLogin = try container.decodeIfPresent(Bool.self, forKey: .launchAtLogin) ?? false
        hapticsEnabled = try container.decodeIfPresent(Bool.self, forKey: .hapticsEnabled) ?? true
        hudMode = try container.decodeIfPresent(HUDMode.self, forKey: .hudMode) ?? .minimal
        hudPosition = try container.decodeIfPresent(HUDPosition.self, forKey: .hudPosition) ?? .bottomCenter
        paused = try container.decodeIfPresent(Bool.self, forKey: .paused) ?? false
        recognitionThreshold = try container.decodeIfPresent(Double.self, forKey: .recognitionThreshold) ?? ShapeLibrary.defaultThreshold
        layouts = try container.decodeIfPresent([PadLayout].self, forKey: .layouts) ?? []
        defaultLayoutID = try container.decodeIfPresent(UUID.self, forKey: .defaultLayoutID) ?? layouts.first?.id ?? UUID()
        appRules = try container.decodeIfPresent([AppLayoutRule].self, forKey: .appRules) ?? []
        globalShapes = try container.decodeIfPresent([ShapeDefinition].self, forKey: .globalShapes) ?? ShapeLibrary.builtInShapes()
        triggerMode = try container.decodeIfPresent(TriggerMode.self, forKey: .triggerMode) ?? .hold
        closeWindowBehavior = try container.decodeIfPresent(CloseWindowBehavior.self, forKey: .closeWindowBehavior) ?? .keepInDock
        hudOpacity = min(max(try container.decodeIfPresent(Double.self, forKey: .hudOpacity) ?? 1, 0.2), 1)
        hudScale = min(max(try container.decodeIfPresent(Double.self, forKey: .hudScale) ?? 1, 0.7), 1.6)
        customPresets = try container.decodeIfPresent([CustomPreset].self, forKey: .customPresets) ?? []
        freezeCursorWhileActive = try container.decodeIfPresent(Bool.self, forKey: .freezeCursorWhileActive) ?? true
    }

    public func layout(forBundleIdentifier bundleIdentifier: String?) -> PadLayout {
        if let bundleIdentifier,
           let rule = appRules.first(where: { $0.bundleIdentifier == bundleIdentifier }),
           let layout = layouts.first(where: { $0.id == rule.layoutID }) {
            return layout
        }
        if let layout = layouts.first(where: { $0.id == defaultLayoutID }) {
            return layout
        }
        return layouts.first ?? PadLayout(name: "Default")
    }
}

public enum LayoutCodec {
    public static let encoder: JSONEncoder = {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        return encoder
    }()

    public static let decoder = JSONDecoder()

    public static func exportLayout(_ layout: PadLayout) throws -> Data {
        try encoder.encode(layout)
    }

    public static func importLayout(from data: Data) throws -> PadLayout {
        try decoder.decode(PadLayout.self, from: data)
    }

    public static func exportSettings(_ settings: AppSettings) throws -> Data {
        try encoder.encode(settings)
    }

    public static func importSettings(from data: Data) throws -> AppSettings {
        try decoder.decode(AppSettings.self, from: data)
    }
}

import Foundation

public enum SliderBinding: Hashable, Codable, Sendable {
    case none
    case volume
    case displayBrightness
    case keyboardBrightness
    case scroll
    case zoom
    case switchApps
    case switchTabs
    case switchDesktops
    case undoRedo
    case mediaScrub
    case custom(up: PadAction, down: PadAction)

    public var displayName: String {
        switch self {
        case .none: return "Off"
        case .volume: return "Volume"
        case .displayBrightness: return "Display Brightness"
        case .keyboardBrightness: return "Keyboard Brightness"
        case .scroll: return "Scroll"
        case .zoom: return "Zoom"
        case .switchApps: return "Switch Apps"
        case .switchTabs: return "Switch Tabs"
        case .switchDesktops: return "Switch Desktops"
        case .undoRedo: return "Undo/Redo"
        case .mediaScrub: return "Media Scrub"
        case .custom: return "Custom Up/Down"
        }
    }

    public var isContinuousLevel: Bool {
        switch self {
        case .volume, .displayBrightness, .keyboardBrightness:
            return true
        default:
            return false
        }
    }

    public func action(for step: Int) -> PadAction {
        guard step != 0 else { return .none }
        let goingUp = step > 0
        switch self {
        case .none:
            return .none
        case .volume:
            return goingUp ? .volumeUp : .volumeDown
        case .displayBrightness:
            return goingUp ? .brightnessUp : .brightnessDown
        case .keyboardBrightness:
            return goingUp ? .keyboardBrightnessUp : .keyboardBrightnessDown
        case .scroll:
            return goingUp
                ? .keyboardShortcut(keyCode: 126, modifiers: [])
                : .keyboardShortcut(keyCode: 125, modifiers: [])
        case .zoom:
            return goingUp
                ? .keyboardShortcut(keyCode: 24, modifiers: .command)
                : .keyboardShortcut(keyCode: 27, modifiers: .command)
        case .switchApps:
            return goingUp
                ? .keyboardShortcut(keyCode: 48, modifiers: .command)
                : .keyboardShortcut(keyCode: 48, modifiers: [.command, .shift])
        case .switchTabs:
            return goingUp ? .nextTab : .previousTab
        case .switchDesktops:
            return goingUp
                ? .keyboardShortcut(keyCode: 124, modifiers: .control)
                : .keyboardShortcut(keyCode: 123, modifiers: .control)
        case .undoRedo:
            return goingUp ? .redo : .undo
        case .mediaScrub:
            return goingUp
                ? .keyboardShortcut(keyCode: 124, modifiers: [])
                : .keyboardShortcut(keyCode: 123, modifiers: [])
        case .custom(let up, let down):
            return goingUp ? up : down
        }
    }
}

public enum SliderEdge: String, Codable, CaseIterable, Sendable, Identifiable {
    case left
    case right
    case bottom

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .left: return "Left Edge"
        case .right: return "Right Edge"
        case .bottom: return "Bottom Edge"
        }
    }

    public var isVertical: Bool { self != .bottom }
}

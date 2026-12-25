import Foundation

/// Every action OpenPad can fire from a button, slider step, or recognized shape.
public enum PadAction: Hashable, Codable, Sendable {
    case none

    case playPause
    case nextTrack
    case previousTrack
    case volumeUp
    case volumeDown
    case volumeSet(Double)
    case mute

    case brightnessUp
    case brightnessDown
    case brightnessSet(Double)
    case keyboardBrightnessUp
    case keyboardBrightnessDown
    case sleepDisplay
    case lockScreen
    case screenshot

    case missionControl
    case appWindows
    case showDesktop
    case spotlight

    case copy
    case paste
    case cut
    case undo
    case redo
    case selectAll

    case newTab
    case closeTab
    case nextTab
    case previousTab
    case back
    case forward
    case reload
    case minimize
    case fullScreen
    case switchToLastApp

    case openApplication(bundleIdentifier: String, name: String)
    case openFile(path: String)
    case openFolder(path: String)
    case openURL(String)

    case keyboardShortcut(keyCode: UInt16, modifiers: ShortcutModifiers)
    case typeText(String)
    case runShortcut(name: String)
    case runShellCommand(String)

    public var displayName: String {
        switch self {
        case .none: return "None"
        case .playPause: return "Play/Pause"
        case .nextTrack: return "Next Track"
        case .previousTrack: return "Previous Track"
        case .volumeUp: return "Volume Up"
        case .volumeDown: return "Volume Down"
        case .volumeSet(let value): return "Volume \(Int((value * 100).rounded()))%"
        case .mute: return "Mute"
        case .brightnessUp: return "Brightness Up"
        case .brightnessDown: return "Brightness Down"
        case .brightnessSet(let value): return "Brightness \(Int((value * 100).rounded()))%"
        case .keyboardBrightnessUp: return "Keyboard Brightness Up"
        case .keyboardBrightnessDown: return "Keyboard Brightness Down"
        case .sleepDisplay: return "Sleep Display"
        case .lockScreen: return "Lock Screen"
        case .screenshot: return "Screenshot"
        case .missionControl: return "Mission Control"
        case .appWindows: return "App Windows"
        case .showDesktop: return "Show Desktop"
        case .spotlight: return "Spotlight"
        case .copy: return "Copy"
        case .paste: return "Paste"
        case .cut: return "Cut"
        case .undo: return "Undo"
        case .redo: return "Redo"
        case .selectAll: return "Select All"
        case .newTab: return "New Tab"
        case .closeTab: return "Close Tab"
        case .nextTab: return "Next Tab"
        case .previousTab: return "Previous Tab"
        case .back: return "Back"
        case .forward: return "Forward"
        case .reload: return "Reload"
        case .minimize: return "Minimize"
        case .fullScreen: return "Full Screen"
        case .switchToLastApp: return "Switch to Last App"
        case .openApplication(_, let name): return "Open \(name)"
        case .openFile(let path): return "Open File \(URL(fileURLWithPath: path).lastPathComponent)"
        case .openFolder(let path): return "Open Folder \(URL(fileURLWithPath: path).lastPathComponent)"
        case .openURL(let url): return "Open \(url)"
        case .keyboardShortcut(let keyCode, let modifiers):
            return "Shortcut \(ShortcutFormatting.display(keyCode: keyCode, modifiers: modifiers))"
        case .typeText(let text):
            let clipped = text.count > 24 ? String(text.prefix(24)) + "…" : text
            return "Type “\(clipped)”"
        case .runShortcut(let name): return "Shortcut: \(name)"
        case .runShellCommand(let command):
            let clipped = command.count > 28 ? String(command.prefix(28)) + "…" : command
            return "Run \(clipped)"
        }
    }

    public var requiresAccessibility: Bool {
        switch self {
        case .none, .playPause, .nextTrack, .previousTrack, .volumeUp, .volumeDown, .volumeSet, .mute,
             .brightnessUp, .brightnessDown, .brightnessSet, .keyboardBrightnessUp, .keyboardBrightnessDown,
             .sleepDisplay, .missionControl, .appWindows, .showDesktop, .spotlight,
             .openApplication, .openFile, .openFolder, .openURL, .runShortcut, .runShellCommand:
            return false
        default:
            return true
        }
    }
}

public struct ShortcutModifiers: OptionSet, Hashable, Codable, Sendable {
    public let rawValue: UInt

    public init(rawValue: UInt) {
        self.rawValue = rawValue
    }

    public static let command = ShortcutModifiers(rawValue: 1 << 0)
    public static let option = ShortcutModifiers(rawValue: 1 << 1)
    public static let control = ShortcutModifiers(rawValue: 1 << 2)
    public static let shift = ShortcutModifiers(rawValue: 1 << 3)
    public static let function = ShortcutModifiers(rawValue: 1 << 4)

    public var displayName: String {
        var parts: [String] = []
        if contains(.control) { parts.append("⌃") }
        if contains(.option) { parts.append("⌥") }
        if contains(.shift) { parts.append("⇧") }
        if contains(.command) { parts.append("⌘") }
        if contains(.function) { parts.append("fn") }
        return parts.joined()
    }
}

public enum ActionCategory: String, CaseIterable, Sendable {
    case media = "Media & Sound"
    case screen = "Screen"
    case system = "macOS System"
    case editing = "Editing"
    case tabs = "Tabs & Windows"
    case open = "Open"
    case custom = "Custom"
}

public struct ActionCatalogItem: Identifiable, Hashable, Sendable {
    public var id: String
    public var category: ActionCategory
    public var title: String
    public var action: PadAction

    public init(id: String, category: ActionCategory, title: String, action: PadAction) {
        self.id = id
        self.category = category
        self.title = title
        self.action = action
    }
}

public enum ActionCatalog {
    public static let items: [ActionCatalogItem] = [
        .init(id: "playPause", category: .media, title: "Play/Pause", action: .playPause),
        .init(id: "nextTrack", category: .media, title: "Next Track", action: .nextTrack),
        .init(id: "previousTrack", category: .media, title: "Previous Track", action: .previousTrack),
        .init(id: "volumeUp", category: .media, title: "Volume Up", action: .volumeUp),
        .init(id: "volumeDown", category: .media, title: "Volume Down", action: .volumeDown),
        .init(id: "mute", category: .media, title: "Mute", action: .mute),
        .init(id: "brightnessUp", category: .screen, title: "Brightness Up", action: .brightnessUp),
        .init(id: "brightnessDown", category: .screen, title: "Brightness Down", action: .brightnessDown),
        .init(id: "keyboardBrightnessUp", category: .screen, title: "Keyboard Brightness Up", action: .keyboardBrightnessUp),
        .init(id: "keyboardBrightnessDown", category: .screen, title: "Keyboard Brightness Down", action: .keyboardBrightnessDown),
        .init(id: "sleepDisplay", category: .screen, title: "Sleep Display", action: .sleepDisplay),
        .init(id: "lockScreen", category: .screen, title: "Lock Screen", action: .lockScreen),
        .init(id: "screenshot", category: .screen, title: "Screenshot", action: .screenshot),
        .init(id: "missionControl", category: .system, title: "Mission Control", action: .missionControl),
        .init(id: "appWindows", category: .system, title: "App Windows", action: .appWindows),
        .init(id: "showDesktop", category: .system, title: "Show Desktop", action: .showDesktop),
        .init(id: "spotlight", category: .system, title: "Spotlight", action: .spotlight),
        .init(id: "copy", category: .editing, title: "Copy", action: .copy),
        .init(id: "paste", category: .editing, title: "Paste", action: .paste),
        .init(id: "cut", category: .editing, title: "Cut", action: .cut),
        .init(id: "undo", category: .editing, title: "Undo", action: .undo),
        .init(id: "redo", category: .editing, title: "Redo", action: .redo),
        .init(id: "selectAll", category: .editing, title: "Select All", action: .selectAll),
        .init(id: "newTab", category: .tabs, title: "New Tab", action: .newTab),
        .init(id: "closeTab", category: .tabs, title: "Close Tab", action: .closeTab),
        .init(id: "nextTab", category: .tabs, title: "Next Tab", action: .nextTab),
        .init(id: "previousTab", category: .tabs, title: "Previous Tab", action: .previousTab),
        .init(id: "back", category: .tabs, title: "Back", action: .back),
        .init(id: "forward", category: .tabs, title: "Forward", action: .forward),
        .init(id: "reload", category: .tabs, title: "Reload", action: .reload),
        .init(id: "minimize", category: .tabs, title: "Minimize", action: .minimize),
        .init(id: "fullScreen", category: .tabs, title: "Full Screen", action: .fullScreen),
        .init(id: "switchToLastApp", category: .tabs, title: "Switch to Last App", action: .switchToLastApp),
        .init(id: "openNotes", category: .open, title: "Open Notes", action: .openApplication(bundleIdentifier: "com.apple.Notes", name: "Notes"))
    ]
}

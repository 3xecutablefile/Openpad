import Foundation

public enum TriggerMode: String, Codable, CaseIterable, Sendable, Identifiable {
    case hold
    case toggle

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .hold: return "Hold"
        case .toggle: return "Toggle"
        }
    }
}

public enum CloseWindowBehavior: String, Codable, CaseIterable, Sendable, Identifiable {
    case keepInDock
    case menuBarOnly

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .keepInDock: return "Keep in Dock"
        case .menuBarOnly: return "Menu Bar Only"
        }
    }
}

public struct CustomPreset: Hashable, Codable, Sendable, Identifiable {
    public var id: UUID
    public var name: String
    public var layout: PadLayout

    public init(id: UUID = UUID(), name: String, layout: PadLayout) {
        self.id = id
        self.name = name
        self.layout = layout
    }
}

public enum CustomPresetLibrary {
    public static func saveCurrent(name: String, from settings: AppSettings) -> CustomPreset {
        let layout = settings.layouts.first(where: { $0.id == settings.defaultLayoutID })
            ?? settings.layouts.first
            ?? PadLayout(name: name)
        var snapshot = layout
        snapshot.id = UUID()
        snapshot.presetIdentifier = nil
        snapshot.name = name
        return CustomPreset(name: name, layout: snapshot)
    }

    public static func rename(id: UUID, to name: String, in settings: inout AppSettings) {
        guard let index = settings.customPresets.firstIndex(where: { $0.id == id }) else { return }
        settings.customPresets[index].name = name
        settings.customPresets[index].layout.name = name
    }

    @discardableResult
    public static func duplicate(id: UUID, in settings: inout AppSettings) -> CustomPreset? {
        guard let source = settings.customPresets.first(where: { $0.id == id }) else { return nil }
        var layout = source.layout
        layout.id = UUID()
        let copy = CustomPreset(name: source.name + " Copy", layout: layout)
        settings.customPresets.append(copy)
        return copy
    }

    public static func delete(id: UUID, in settings: inout AppSettings) {
        settings.customPresets.removeAll { $0.id == id }
    }
}

public struct TriggerGate: Sendable {
    public var mode: TriggerMode
    public private(set) var padActive = false
    private var modifierWasHeld = false
    private var suppressUntilRelease = false

    public init(mode: TriggerMode = .hold) {
        self.mode = mode
    }

    @discardableResult
    public mutating func update(modifierHeld: Bool) -> Bool {
        if suppressUntilRelease {
            if !modifierHeld {
                suppressUntilRelease = false
            }
            padActive = false
            modifierWasHeld = modifierHeld
            return false
        }
        switch mode {
        case .hold:
            padActive = modifierHeld
        case .toggle:
            if modifierHeld && !modifierWasHeld {
                padActive.toggle()
            }
        }
        modifierWasHeld = modifierHeld
        return padActive
    }

    /// Immediately turns the pad off. Hold mode stays off until the trigger key is released.
    public mutating func forceDeactivate() {
        padActive = false
        suppressUntilRelease = true
    }

    public mutating func reset() {
        padActive = false
        modifierWasHeld = false
        suppressUntilRelease = false
    }
}

public enum URLValidation {
    public static func isValid(_ string: String) -> Bool {
        let trimmed = string.trimmingCharacters(in: .whitespacesAndNewlines)
        guard let url = URL(string: trimmed), let scheme = url.scheme?.lowercased() else {
            return false
        }
        guard scheme == "http" || scheme == "https" else { return false }
        return url.host != nil && !(url.host ?? "").isEmpty
    }
}

public enum ConfigArchive {
    public static func export(_ settings: AppSettings) throws -> Data {
        try LayoutCodec.exportSettings(settings)
    }

    public static func importSettings(from data: Data) throws -> AppSettings {
        let settings = try LayoutCodec.importSettings(from: data)
        guard !settings.layouts.isEmpty else {
            throw ConfigArchiveError.emptyLayouts
        }
        return settings
    }
}

public enum ConfigArchiveError: Error, LocalizedError, Equatable {
    case emptyLayouts

    public var errorDescription: String? {
        switch self {
        case .emptyLayouts:
            return "The file does not contain any layouts."
        }
    }
}

public struct ActivityLogEntry: Hashable, Sendable, Identifiable {
    public enum Kind: String, Sendable {
        case trigger
        case action
        case error
        case info
    }

    public var id: UUID
    public var date: Date
    public var kind: Kind
    public var message: String

    public init(id: UUID = UUID(), date: Date = Date(), kind: Kind, message: String) {
        self.id = id
        self.date = date
        self.kind = kind
        self.message = message
    }
}

public struct ActivityLog: Sendable {
    public private(set) var entries: [ActivityLogEntry]
    public var limit: Int

    public init(limit: Int = 50) {
        self.entries = []
        self.limit = max(limit, 1)
    }

    public mutating func append(kind: ActivityLogEntry.Kind, message: String, date: Date = Date()) {
        entries.append(ActivityLogEntry(date: date, kind: kind, message: message))
        if entries.count > limit {
            entries.removeFirst(entries.count - limit)
        }
    }

    public mutating func clear() {
        entries.removeAll()
    }
}

public enum ShortcutFormatting {
    public static func display(keyCode: UInt16, modifiers: ShortcutModifiers) -> String {
        modifiers.displayName + keyName(for: keyCode)
    }

    public static func keyName(for keyCode: UInt16) -> String {
        keyNames[keyCode] ?? "Key \(keyCode)"
    }

    private static let keyNames: [UInt16: String] = [
        0: "A", 1: "S", 2: "D", 3: "F", 4: "H", 5: "G", 6: "Z", 7: "X", 8: "C", 9: "V",
        11: "B", 12: "Q", 13: "W", 14: "E", 15: "R", 16: "Y", 17: "T", 18: "1", 19: "2",
        20: "3", 21: "4", 22: "6", 23: "5", 24: "=", 25: "9", 26: "7", 27: "-", 28: "8",
        29: "0", 30: "]", 31: "O", 32: "U", 33: "[", 34: "I", 35: "P", 36: "↩", 37: "L",
        38: "J", 39: "'", 40: "K", 41: ";", 42: "\\", 43: ",", 44: "/", 45: "N", 46: "M",
        47: ".", 48: "⇥", 49: "Space", 50: "`", 51: "⌫", 53: "⎋",
        96: "F5", 97: "F6", 98: "F7", 99: "F3", 100: "F8", 101: "F9",
        103: "F11", 105: "F13", 107: "F14", 109: "F10", 111: "F12",
        115: "↖", 116: "⇞", 117: "⌦", 119: "↘", 121: "⇟",
        123: "←", 124: "→", 125: "↓", 126: "↑"
    ]
}

extension PadAction {
    public var shortcutDisplayName: String {
        if case .keyboardShortcut(let keyCode, let modifiers) = self {
            return ShortcutFormatting.display(keyCode: keyCode, modifiers: modifiers)
        }
        return displayName
    }
}

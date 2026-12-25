import Foundation
import OpenPadCore

enum SettingsStore {
    static var directoryURL: URL {
        let base = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first
            ?? URL(fileURLWithPath: NSHomeDirectory()).appendingPathComponent("Library/Application Support")
        return base.appendingPathComponent("OpenPad", isDirectory: true)
    }

    static var fileURL: URL {
        directoryURL.appendingPathComponent("settings.json")
    }

    static func load() -> AppSettings {
        do {
            let data = try Data(contentsOf: fileURL)
            return try LayoutCodec.importSettings(from: data)
        } catch {
            return PresetCatalog.factorySettings()
        }
    }

    static func save(_ settings: AppSettings) {
        do {
            try FileManager.default.createDirectory(at: directoryURL, withIntermediateDirectories: true)
            let data = try LayoutCodec.exportSettings(settings)
            try data.write(to: fileURL, options: .atomic)
        } catch {
            NSLog("OpenPad: failed to save settings: \(error.localizedDescription)")
        }
    }
}

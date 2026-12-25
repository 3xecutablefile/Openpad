import SwiftUI
import OpenPadCore

struct MenuBarView: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.openSettings) private var openSettings

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("OpenPad")
                .font(.headline)
            Text(model.settings.paused ? "Paused" : "Layout: \(model.currentLayoutName)")
                .foregroundStyle(.secondary)
            if !model.permissionTrusted {
                Text("Input permission needed for pointer freeze and shortcuts.")
                    .font(.caption)
                    .foregroundStyle(.orange)
            }
            Divider()
            Button(model.settings.paused ? "Resume" : "Pause") {
                model.togglePaused()
            }
            Menu("Switch Preset") {
                ForEach(PresetCatalog.all) { preset in
                    Button(preset.name) {
                        model.applyPreset(preset)
                    }
                }
            }
            Button("Open Settings…") {
                NSApp.activate(ignoringOtherApps: true)
                openSettings()
            }
            Divider()
            Button("Quit OpenPad") {
                NSApp.terminate(nil)
            }
        }
        .padding(12)
        .frame(width: 260)
    }
}

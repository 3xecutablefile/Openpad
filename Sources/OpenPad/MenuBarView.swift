import AppKit
import SwiftUI
import OpenPadCore

struct MenuBarView: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.openWindow) private var openWindow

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
            Button("Open OpenPad…") {
                openMainWindow()
            }
            Button(model.settings.paused ? "Resume" : "Pause") {
                model.togglePaused()
            }
            Menu("Switch Preset") {
                ForEach(PresetCatalog.starter) { preset in
                    Button(preset.name) {
                        model.applyPreset(preset)
                    }
                }
                Divider()
                ForEach(PresetCatalog.all) { preset in
                    Button(preset.name) {
                        model.applyPreset(preset)
                    }
                }
                if !model.settings.customPresets.isEmpty {
                    Divider()
                    ForEach(model.settings.customPresets) { preset in
                        Button(preset.name) {
                            model.applyCustomPreset(preset)
                        }
                    }
                }
            }
            Divider()
            Button("Quit OpenPad") {
                NSApp.terminate(nil)
            }
        }
        .padding(12)
        .frame(width: 260)
        .background(OpenWindowBridge())
    }

    private func openMainWindow() {
        NSApp.setActivationPolicy(.regular)
        NSApp.activate(ignoringOtherApps: true)
        openWindow(id: "main")
        WindowCoordinator.shared.showMainWindow()
    }
}

struct OpenWindowBridge: View {
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        Color.clear
            .frame(width: 0, height: 0)
            .onReceive(NotificationCenter.default.publisher(for: WindowCoordinator.openMainWindow)) { _ in
                NSApp.setActivationPolicy(.regular)
                NSApp.activate(ignoringOtherApps: true)
                openWindow(id: "main")
            }
    }
}

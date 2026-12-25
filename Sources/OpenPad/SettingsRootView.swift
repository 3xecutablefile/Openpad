import SwiftUI
import OpenPadCore

struct SettingsRootView: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        TabView {
            GeneralSettingsView()
                .tabItem { Label("General", systemImage: "gearshape") }
            LayoutsSettingsView()
                .tabItem { Label("Layouts", systemImage: "rectangle.3.group") }
            SlidersSettingsView()
                .tabItem { Label("Sliders", systemImage: "slider.vertical.3") }
            ButtonsSettingsView()
                .tabItem { Label("Buttons", systemImage: "square.grid.3x1.below.line.grid.1x2") }
            ShapesSettingsView()
                .tabItem { Label("Shapes", systemImage: "scribble") }
            PermissionsSettingsView()
                .tabItem { Label("Permissions", systemImage: "lock.shield") }
        }
        .padding(12)
        .environmentObject(model)
    }
}

struct GeneralSettingsView: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        Form {
            Picker("Trigger key", selection: triggerBinding) {
                ForEach(ModifierKey.allCases) { key in
                    Text(key.displayName).tag(key)
                }
            }
            Text("Hold this key to turn the trackpad into a control pad. Right Option is the default so it does not clash with Copy and Paste.")
                .font(.caption)
                .foregroundStyle(.secondary)
            Toggle("Launch at login", isOn: launchBinding)
            Toggle("Haptic ticks", isOn: hapticsBinding)
            Toggle("Freeze Cursor While Active", isOn: freezeCursorBinding)
            Picker("HUD", selection: hudModeBinding) {
                ForEach(HUDMode.allCases) { mode in
                    Text(mode.displayName).tag(mode)
                }
            }
            Picker("HUD position", selection: hudPositionBinding) {
                ForEach(HUDPosition.allCases) { position in
                    Text(position.displayName).tag(position)
                }
            }
            Toggle("Paused", isOn: pausedBinding)
            LabeledContent("Trackpad") {
                Text(model.trackpadAvailable ? "Raw multitouch connected" : "No trackpad device found")
            }
        }
        .formStyle(.grouped)
    }

    private var triggerBinding: Binding<ModifierKey> {
        Binding(get: { model.settings.triggerKey }, set: { value in model.updateSettings { $0.triggerKey = value } })
    }
    private var launchBinding: Binding<Bool> {
        Binding(get: { model.settings.launchAtLogin }, set: { value in model.updateSettings { $0.launchAtLogin = value } })
    }
    private var hapticsBinding: Binding<Bool> {
        Binding(get: { model.settings.hapticsEnabled }, set: { value in model.updateSettings { $0.hapticsEnabled = value } })
    }
    private var freezeCursorBinding: Binding<Bool> {
        Binding(get: { model.settings.freezeCursorWhileActive }, set: { value in model.updateSettings { $0.freezeCursorWhileActive = value } })
    }
    private var hudModeBinding: Binding<HUDMode> {
        Binding(get: { model.settings.hudMode }, set: { value in model.updateSettings { $0.hudMode = value } })
    }
    private var hudPositionBinding: Binding<HUDPosition> {
        Binding(get: { model.settings.hudPosition }, set: { value in model.updateSettings { $0.hudPosition = value } })
    }
    private var pausedBinding: Binding<Bool> {
        Binding(get: { model.settings.paused }, set: { value in model.updateSettings { $0.paused = value } })
    }
}

struct PermissionsSettingsView: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        Form {
            LabeledContent("Status") {
                Text(model.permissionTrusted ? "Granted" : "Not granted")
                    .foregroundStyle(model.permissionTrusted ? .green : .orange)
            }
            Text(Permissions.guidance)
            VStack(alignment: .leading, spacing: 8) {
                Text("macOS 14–26").font(.headline)
                Text("System Settings → Privacy & Security → Accessibility → enable OpenPad.")
                Text("macOS 27.0–27.2").font(.headline)
                Text("System Settings → Device Control and Data Access → enable OpenPad.")
                Text("macOS 27.3+").font(.headline)
                Text("System Settings → Privacy & Security → System & App Protection Override → enable OpenPad.")
            }
            .font(.callout)
            HStack {
                Button("Request Permission") { Permissions.promptIfNeeded() }
                Button("Open System Settings") { Permissions.openSystemSettings() }
            }
            Text("Without this permission the pad can still read touches, change volume and brightness, and open apps, but it cannot freeze the pointer, hide clicks, or send keyboard shortcuts.")
                .font(.caption)
                .foregroundStyle(.secondary)
        }
        .formStyle(.grouped)
    }
}

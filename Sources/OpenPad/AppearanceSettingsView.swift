import SwiftUI
import OpenPadCore

struct AppearanceSettingsView: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        Form {
            Section("Trigger") {
                Picker("Activation key", selection: triggerBinding) {
                    ForEach(ModifierKey.allCases) { key in
                        Text(key.displayName).tag(key)
                    }
                }
                Picker("Mode", selection: triggerModeBinding) {
                    ForEach(TriggerMode.allCases) { mode in
                        Text(mode.displayName).tag(mode)
                    }
                }
                Toggle("Freeze Cursor While Active", isOn: freezeCursorBinding)
                Text(model.settings.triggerMode == .hold
                     ? "Hold the key to turn the trackpad into a control pad. Release to restore normal pointing. Escape cancels immediately."
                     : "Press the key once to turn the pad on, and again to turn it off. Escape cancels immediately.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                Text("Freeze Cursor While Active keeps the pointer still for the whole time the pad is on, so clicks never land in the app behind OpenPad.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }

            Section("Zone layout") {
                labeledSlider("Edge width", value: metricBinding(\.edgeWidth), range: 0.06...0.24)
                labeledSlider("Top bar height", value: metricBinding(\.topHeight), range: 0.10...0.30)
                labeledSlider("Bottom bar height", value: metricBinding(\.bottomHeight), range: 0.06...0.24)
                TrackpadDiagramView(
                    layout: previewLayout,
                    selectedZone: Binding(get: { model.selectedZone }, set: { model.selectedZone = $0 }),
                    metricsOverride: previewLayout.metrics
                )
                .frame(height: 180)
            }

            Section("Feedback") {
                Toggle("Haptic ticks", isOn: hapticsBinding)
            }

            Section("Overlay HUD") {
                Picker("Style", selection: hudModeBinding) {
                    ForEach(HUDMode.allCases) { mode in
                        Text(mode.displayName).tag(mode)
                    }
                }
                Text("The overlay is click-through and never takes focus, so shortcuts still go to the app you are using. Full Pad Overlay shows the live finger dot and hovered button.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                Picker("Position", selection: hudPositionBinding) {
                    ForEach(HUDPosition.allCases) { position in
                        Text(position.displayName).tag(position)
                    }
                }
                labeledSlider("Opacity", value: hudOpacityBinding, range: 0.2...1)
                labeledSlider("Scale", value: hudScaleBinding, range: 0.7...1.6)
            }

            Section("App") {
                Toggle("Launch at login", isOn: launchBinding)
                Picker("When the window closes", selection: closeBehaviorBinding) {
                    ForEach(CloseWindowBehavior.allCases) { behavior in
                        Text(behavior.displayName).tag(behavior)
                    }
                }
                Text("Keep in Dock leaves OpenPad visible in the Dock. Menu Bar Only hides the Dock icon until you open the window again.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
        .formStyle(.grouped)
        .padding(8)
    }

    private var previewLayout: PadLayout {
        model.currentLayout
    }

    private func labeledSlider(_ title: String, value: Binding<Double>, range: ClosedRange<Double>) -> some View {
        VStack(alignment: .leading) {
            HStack {
                Text(title)
                Spacer()
                Text(String(format: "%.2f", value.wrappedValue)).foregroundStyle(.secondary)
            }
            Slider(value: value, in: range)
        }
    }

    private var triggerBinding: Binding<ModifierKey> {
        Binding(get: { model.settings.triggerKey }, set: { value in model.updateSettings { $0.triggerKey = value } })
    }
    private var triggerModeBinding: Binding<TriggerMode> {
        Binding(get: { model.settings.triggerMode }, set: { value in model.updateSettings { $0.triggerMode = value } })
    }
    private var freezeCursorBinding: Binding<Bool> {
        Binding(get: { model.settings.freezeCursorWhileActive }, set: { value in model.updateSettings { $0.freezeCursorWhileActive = value } })
    }
    private var hapticsBinding: Binding<Bool> {
        Binding(get: { model.settings.hapticsEnabled }, set: { value in model.updateSettings { $0.hapticsEnabled = value } })
    }
    private var hudModeBinding: Binding<HUDMode> {
        Binding(get: { model.settings.hudMode }, set: { value in model.updateSettings { $0.hudMode = value } })
    }
    private var hudPositionBinding: Binding<HUDPosition> {
        Binding(get: { model.settings.hudPosition }, set: { value in model.updateSettings { $0.hudPosition = value } })
    }
    private var hudOpacityBinding: Binding<Double> {
        Binding(get: { model.settings.hudOpacity }, set: { value in model.updateSettings { $0.hudOpacity = value } })
    }
    private var hudScaleBinding: Binding<Double> {
        Binding(get: { model.settings.hudScale }, set: { value in model.updateSettings { $0.hudScale = value } })
    }
    private var launchBinding: Binding<Bool> {
        Binding(get: { model.settings.launchAtLogin }, set: { value in model.updateSettings { $0.launchAtLogin = value } })
    }
    private var closeBehaviorBinding: Binding<CloseWindowBehavior> {
        Binding(get: { model.settings.closeWindowBehavior }, set: { value in model.updateSettings { $0.closeWindowBehavior = value } })
    }

    private func metricBinding(_ keyPath: WritableKeyPath<ZoneMetrics, Double>) -> Binding<Double> {
        Binding(
            get: { model.currentLayout.metrics[keyPath: keyPath] },
            set: { value in model.updateCurrentLayout { $0.metrics[keyPath: keyPath] = value } }
        )
    }
}

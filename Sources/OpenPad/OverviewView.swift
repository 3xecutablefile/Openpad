import SwiftUI
import OpenPadCore

struct OverviewView: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                if !model.permissionTrusted {
                    permissionCard
                }

                HStack(alignment: .center, spacing: 16) {
                    VStack(alignment: .leading, spacing: 6) {
                        Text("OpenPad")
                            .font(.largeTitle.weight(.semibold))
                        Text(model.settings.paused ? "Paused — trackpad behaves normally." : "Enabled — hold \(model.settings.triggerKey.displayName) to use the pad. The pointer stays put while the pad is active.")
                            .foregroundStyle(.secondary)
                    }
                    Spacer()
                    statusBadge
                    Toggle("Enabled", isOn: enabledBinding)
                        .toggleStyle(.switch)
                        .labelsHidden()
                    Text(model.settings.paused ? "Paused" : "Enabled")
                        .font(.headline)
                }

                TrackpadDiagramView(
                    layout: model.currentLayout,
                    selectedZone: selectedZoneBinding,
                    liveHUD: model.hud.isVisible ? model.hud : nil
                )
                .frame(minHeight: 280)

                selectedZoneCard

                HStack {
                    Label(model.trackpadAvailable ? "Trackpad connected" : "No trackpad found", systemImage: model.trackpadAvailable ? "checkmark.circle" : "exclamationmark.triangle")
                    Spacer()
                    Label(
                        model.eventTapActive ? "Event tap live" : "Event tap inactive",
                        systemImage: model.eventTapActive ? "dot.radiowaves.left.and.right" : "exclamationmark.triangle"
                    )
                    .foregroundStyle(model.eventTapActive ? Color.secondary : Color.orange)
                    Spacer()
                    Text("Layout: \(model.currentLayoutName)")
                        .foregroundStyle(.secondary)
                }
                .font(.callout)
            }
            .padding(20)
        }
    }

    private var permissionCard: some View {
        VStack(alignment: .leading, spacing: 10) {
            Label("Accessibility permission needed", systemImage: "lock.shield")
                .font(.headline)
            Text(Permissions.guidance)
                .font(.callout)
                .foregroundStyle(.secondary)
            HStack {
                Button("Open Accessibility Settings") {
                    model.requestPermission()
                }
                .buttonStyle(.borderedProminent)
                Button("Recheck") {
                    model.recheckPermission()
                }
            }
        }
        .padding(14)
        .background(Color.orange.opacity(0.12), in: RoundedRectangle(cornerRadius: 12, style: .continuous))
    }

    private var statusBadge: some View {
        Text(model.settings.paused ? "Paused" : "Live")
            .font(.caption.weight(.semibold))
            .padding(.horizontal, 10)
            .padding(.vertical, 4)
            .background((model.settings.paused ? Color.orange : Color.green).opacity(0.18), in: Capsule())
    }

    private var selectedZoneBinding: Binding<PadZone> {
        Binding(get: { model.selectedZone }, set: { model.selectedZone = $0 })
    }

    private var enabledBinding: Binding<Bool> {
        Binding(
            get: { !model.settings.paused },
            set: { enabled in
                model.updateSettings { $0.paused = !enabled }
            }
        )
    }

    @ViewBuilder
    private var selectedZoneCard: some View {
        let layout = model.currentLayout
        VStack(alignment: .leading, spacing: 8) {
            Text(model.selectedZone.displayName)
                .font(.headline)
            switch model.selectedZone {
            case .leftEdge:
                zoneActionRow(title: layout.leftSlider.binding.displayName, action: layout.leftSlider.binding.action(for: 1))
            case .rightEdge:
                zoneActionRow(title: layout.rightSlider.binding.displayName, action: layout.rightSlider.binding.action(for: 1))
            case .bottomEdge:
                zoneActionRow(title: layout.bottomSlider.binding.displayName, action: layout.bottomSlider.binding.action(for: 1))
            case .topButtons:
                ForEach(layout.buttons) { button in
                    HStack {
                        if let symbol = button.symbolName {
                            Image(systemName: symbol)
                        }
                        Text(button.label)
                        Spacer()
                        Text(button.action.displayName)
                            .foregroundStyle(.secondary)
                        Button("Test") { model.testAction(button.action) }
                            .disabled(!button.isEnabled)
                    }
                }
            case .middleDraw:
                ForEach(layout.shapes) { shape in
                    HStack {
                        Text(shape.name)
                        Spacer()
                        Text(shape.action.displayName).foregroundStyle(.secondary)
                        Button("Test") { model.testAction(shape.action) }
                    }
                }
            case .none:
                Text("Select a zone on the diagram.")
                    .foregroundStyle(.secondary)
            }
            Button("Edit This Zone") {
                model.selectedSidebar = .zones
            }
        }
        .padding(14)
        .background(Color.secondary.opacity(0.06), in: RoundedRectangle(cornerRadius: 12, style: .continuous))
    }

    private func zoneActionRow(title: String, action: PadAction) -> some View {
        HStack {
            Text(title)
            Spacer()
            Button("Test") { model.testAction(action) }
        }
    }
}

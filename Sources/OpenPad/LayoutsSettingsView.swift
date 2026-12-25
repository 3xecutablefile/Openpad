import AppKit
import SwiftUI
import UniformTypeIdentifiers
import OpenPadCore

struct LayoutsSettingsView: View {
    @EnvironmentObject private var model: AppModel
    @State private var selectedLayoutID: UUID?
    @State private var newRuleBundle = ""
    @State private var newRuleName = ""

    var body: some View {
        HSplitView {
            List(selection: $selectedLayoutID) {
                ForEach(model.settings.layouts) { layout in
                    Text(layout.name).tag(layout.id)
                }
            }
            .frame(minWidth: 180)

            Form {
                if let layout = selectedLayout {
                    TextField("Name", text: layoutNameBinding(layout.id))
                    Toggle("Left edge", isOn: zoneBinding(layout.id, \.leftEdge))
                    Toggle("Right edge", isOn: zoneBinding(layout.id, \.rightEdge))
                    Toggle("Bottom edge", isOn: zoneBinding(layout.id, \.bottomEdge))
                    Toggle("Top buttons", isOn: zoneBinding(layout.id, \.topButtons))
                    Toggle("Middle draw pad", isOn: zoneBinding(layout.id, \.middleDraw))
                    Button("Make Default") {
                        model.updateSettings { $0.defaultLayoutID = layout.id }
                    }
                    HStack {
                        Button("Export JSON…") { export(layout) }
                        Button("Import JSON…") { importLayout() }
                    }
                }

                Section("Presets") {
                    ForEach(PresetCatalog.all) { preset in
                        HStack {
                            VStack(alignment: .leading) {
                                Text(preset.name)
                                Text(preset.summary).font(.caption).foregroundStyle(.secondary)
                            }
                            Spacer()
                            Button("Apply") { model.applyPreset(preset) }
                        }
                    }
                }

                Section("Per-app rules") {
                    ForEach(model.settings.appRules) { rule in
                        HStack {
                            Text("\(rule.appName) → \(layoutName(rule.layoutID))")
                            Spacer()
                            Button("Remove") {
                                model.updateSettings { settings in
                                    settings.appRules.removeAll { $0.id == rule.id }
                                }
                            }
                        }
                    }
                    TextField("App name", text: $newRuleName)
                    TextField("Bundle identifier", text: $newRuleBundle)
                    Button("Add Rule for Selected Layout") {
                        guard let layoutID = selectedLayoutID ?? model.settings.layouts.first?.id,
                              !newRuleBundle.isEmpty else { return }
                        model.updateSettings { settings in
                            settings.appRules.append(
                                AppLayoutRule(
                                    bundleIdentifier: newRuleBundle,
                                    appName: newRuleName.isEmpty ? newRuleBundle : newRuleName,
                                    layoutID: layoutID
                                )
                            )
                        }
                        newRuleBundle = ""
                        newRuleName = ""
                    }
                }
            }
            .formStyle(.grouped)
        }
        .onAppear {
            selectedLayoutID = model.settings.defaultLayoutID
        }
    }

    private var selectedLayout: PadLayout? {
        model.settings.layouts.first { $0.id == selectedLayoutID }
    }

    private func layoutName(_ id: UUID) -> String {
        model.settings.layouts.first { $0.id == id }?.name ?? "Unknown"
    }

    private func layoutNameBinding(_ id: UUID) -> Binding<String> {
        Binding(
            get: { model.settings.layouts.first { $0.id == id }?.name ?? "" },
            set: { name in
                model.updateSettings { settings in
                    if let index = settings.layouts.firstIndex(where: { $0.id == id }) {
                        settings.layouts[index].name = name
                    }
                }
            }
        )
    }

    private func zoneBinding(_ id: UUID, _ keyPath: WritableKeyPath<ZoneEnablement, Bool>) -> Binding<Bool> {
        Binding(
            get: { model.settings.layouts.first { $0.id == id }?.zones[keyPath: keyPath] ?? false },
            set: { value in
                model.updateSettings { settings in
                    if let index = settings.layouts.firstIndex(where: { $0.id == id }) {
                        settings.layouts[index].zones[keyPath: keyPath] = value
                    }
                }
            }
        )
    }

    private func export(_ layout: PadLayout) {
        let panel = NSSavePanel()
        panel.allowedContentTypes = [.json]
        panel.nameFieldStringValue = "\(layout.name).openpad.json"
        if panel.runModal() == .OK, let url = panel.url {
            model.exportLayout(layout, to: url)
        }
    }

    private func importLayout() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.json]
        if panel.runModal() == .OK, let url = panel.url {
            model.importLayout(from: url)
        }
    }
}

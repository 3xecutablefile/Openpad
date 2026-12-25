import SwiftUI
import OpenPadCore

struct PresetsView: View {
    @EnvironmentObject private var model: AppModel
    @State private var newPresetName = "My Preset"
    @State private var renameText = ""
    @State private var selectedCustomID: UUID?

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                Text("Presets")
                    .font(.largeTitle.weight(.semibold))
                Text("Apply a starter profile, keep the full layout catalog, or save the current pad as a custom preset.")
                    .foregroundStyle(.secondary)

                section("Starter presets") {
                    ForEach(PresetCatalog.starter) { preset in
                        presetRow(name: preset.name, summary: preset.summary) {
                            model.applyPreset(preset)
                        }
                    }
                }

                section("All built-in layouts") {
                    ForEach(PresetCatalog.all) { preset in
                        presetRow(name: preset.name, summary: preset.summary) {
                            model.applyPreset(preset)
                        }
                    }
                }

                section("Custom presets") {
                    HStack {
                        TextField("Preset name", text: $newPresetName)
                        Button("Save Current as Custom Preset") {
                            let name = newPresetName.trimmingCharacters(in: .whitespacesAndNewlines)
                            guard !name.isEmpty else { return }
                            model.saveCurrentAsCustomPreset(name: name)
                        }
                    }
                    if model.settings.customPresets.isEmpty {
                        Text("No custom presets yet.")
                            .foregroundStyle(.secondary)
                    }
                    ForEach(model.settings.customPresets) { preset in
                        VStack(alignment: .leading, spacing: 8) {
                            HStack {
                                Text(preset.name).font(.headline)
                                Spacer()
                                Button("Apply") { model.applyCustomPreset(preset) }
                                Button("Duplicate") {
                                    model.updateSettings { settings in
                                        _ = CustomPresetLibrary.duplicate(id: preset.id, in: &settings)
                                    }
                                }
                                Button("Delete", role: .destructive) {
                                    model.updateSettings { settings in
                                        CustomPresetLibrary.delete(id: preset.id, in: &settings)
                                    }
                                }
                            }
                            HStack {
                                TextField("Rename", text: renameBinding(for: preset))
                                Button("Rename") {
                                    let name = renameText.trimmingCharacters(in: .whitespacesAndNewlines)
                                    guard !name.isEmpty else { return }
                                    model.updateSettings { settings in
                                        CustomPresetLibrary.rename(id: preset.id, to: name, in: &settings)
                                    }
                                }
                            }
                        }
                        .padding(10)
                        .background(Color.secondary.opacity(0.06), in: RoundedRectangle(cornerRadius: 10))
                    }
                }
            }
            .padding(20)
        }
    }

    private func section<Content: View>(_ title: String, @ViewBuilder content: () -> Content) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(title).font(.title2.weight(.semibold))
            content()
        }
    }

    private func presetRow(name: String, summary: String, apply: @escaping () -> Void) -> some View {
        HStack {
            VStack(alignment: .leading) {
                Text(name).font(.headline)
                Text(summary).font(.caption).foregroundStyle(.secondary)
            }
            Spacer()
            Button("Apply", action: apply)
        }
        .padding(10)
        .background(Color.secondary.opacity(0.06), in: RoundedRectangle(cornerRadius: 10))
    }

    private func renameBinding(for preset: CustomPreset) -> Binding<String> {
        Binding(
            get: { selectedCustomID == preset.id ? renameText : preset.name },
            set: { value in
                selectedCustomID = preset.id
                renameText = value
            }
        )
    }
}

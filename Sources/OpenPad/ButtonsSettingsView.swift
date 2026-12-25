import SwiftUI
import OpenPadCore

struct ButtonsSettingsView: View {
    @EnvironmentObject private var model: AppModel
    @State private var layoutID: UUID?

    var body: some View {
        Form {
            Picker("Layout", selection: Binding(get: { layoutID }, set: { layoutID = $0 })) {
                ForEach(model.settings.layouts) { layout in
                    Text(layout.name).tag(Optional(layout.id))
                }
            }
            if let layoutID, let layout = model.settings.layouts.first(where: { $0.id == layoutID }) {
                Stepper("Button count: \(layout.buttons.count)", value: countBinding(layoutID), in: 1...8)
                ForEach(Array(layout.buttons.enumerated()), id: \.element.id) { index, button in
                    Section("Button \(index + 1)") {
                        TextField("Label", text: labelBinding(layoutID, index: index))
                        ActionPicker(action: actionBinding(layoutID, index: index))
                        if layout.buttons.count <= 3 {
                            Slider(value: widthBinding(layoutID, index: index), in: 0.2...3) {
                                Text("Relative width")
                            }
                            Text(String(format: "Width %.2f", button.relativeWidth))
                                .font(.caption)
                                .foregroundStyle(.secondary)
                        }
                    }
                }
            }
        }
        .formStyle(.grouped)
        .onAppear { layoutID = model.settings.defaultLayoutID }
    }

    private func countBinding(_ layoutID: UUID) -> Binding<Int> {
        Binding(
            get: { model.settings.layouts.first { $0.id == layoutID }?.buttons.count ?? 1 },
            set: { count in
                model.updateSettings { settings in
                    guard let index = settings.layouts.firstIndex(where: { $0.id == layoutID }) else { return }
                    var buttons = settings.layouts[index].buttons
                    if count > buttons.count {
                        while buttons.count < count {
                            buttons.append(PadButton(label: "Button \(buttons.count + 1)", action: .none))
                        }
                    } else if count < buttons.count {
                        buttons = Array(buttons.prefix(count))
                    }
                    settings.layouts[index].buttons = buttons
                }
            }
        )
    }

    private func labelBinding(_ layoutID: UUID, index: Int) -> Binding<String> {
        Binding(
            get: {
                let buttons = model.settings.layouts.first { $0.id == layoutID }?.buttons ?? []
                return buttons.indices.contains(index) ? buttons[index].label : ""
            },
            set: { value in
                model.updateSettings { settings in
                    guard let layoutIndex = settings.layouts.firstIndex(where: { $0.id == layoutID }),
                          settings.layouts[layoutIndex].buttons.indices.contains(index) else { return }
                    settings.layouts[layoutIndex].buttons[index].label = value
                }
            }
        )
    }

    private func actionBinding(_ layoutID: UUID, index: Int) -> Binding<PadAction> {
        Binding(
            get: {
                let buttons = model.settings.layouts.first { $0.id == layoutID }?.buttons ?? []
                return buttons.indices.contains(index) ? buttons[index].action : .none
            },
            set: { value in
                model.updateSettings { settings in
                    guard let layoutIndex = settings.layouts.firstIndex(where: { $0.id == layoutID }),
                          settings.layouts[layoutIndex].buttons.indices.contains(index) else { return }
                    settings.layouts[layoutIndex].buttons[index].action = value
                }
            }
        )
    }

    private func widthBinding(_ layoutID: UUID, index: Int) -> Binding<Double> {
        Binding(
            get: {
                let buttons = model.settings.layouts.first { $0.id == layoutID }?.buttons ?? []
                return buttons.indices.contains(index) ? buttons[index].relativeWidth : 1
            },
            set: { value in
                model.updateSettings { settings in
                    guard let layoutIndex = settings.layouts.firstIndex(where: { $0.id == layoutID }),
                          settings.layouts[layoutIndex].buttons.indices.contains(index) else { return }
                    settings.layouts[layoutIndex].buttons[index].relativeWidth = value
                }
            }
        )
    }
}

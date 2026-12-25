import SwiftUI
import OpenPadCore

struct SlidersSettingsView: View {
    @EnvironmentObject private var model: AppModel
    @State private var layoutID: UUID?

    var body: some View {
        Form {
            Picker("Layout", selection: layoutSelection) {
                ForEach(model.settings.layouts) { layout in
                    Text(layout.name).tag(Optional(layout.id))
                }
            }
            if let layoutID {
                sliderSection("Left edge", layoutID: layoutID, edge: .left)
                sliderSection("Right edge", layoutID: layoutID, edge: .right)
                sliderSection("Bottom edge", layoutID: layoutID, edge: .bottom)
            }
        }
        .formStyle(.grouped)
        .onAppear { layoutID = model.settings.defaultLayoutID }
    }

    private var layoutSelection: Binding<UUID?> {
        Binding(get: { layoutID }, set: { layoutID = $0 })
    }

    @ViewBuilder
    private func sliderSection(_ title: String, layoutID: UUID, edge: SliderEdge) -> some View {
        Section(title) {
            Picker("Binding", selection: binding(for: layoutID, edge: edge)) {
                ForEach(SliderChoice.allCases) { choice in
                    Text(choice.title).tag(choice)
                }
            }
            Slider(value: stepBinding(for: layoutID, edge: edge), in: 0.01...0.12) {
                Text("Step size")
            }
            Toggle("Invert", isOn: invertBinding(for: layoutID, edge: edge))
        }
    }

    private func slot(layoutID: UUID, edge: SliderEdge) -> SliderSlot {
        guard let layout = model.settings.layouts.first(where: { $0.id == layoutID }) else {
            return SliderSlot(binding: .none)
        }
        switch edge {
        case .left: return layout.leftSlider
        case .right: return layout.rightSlider
        case .bottom: return layout.bottomSlider
        }
    }

    private func updateSlot(layoutID: UUID, edge: SliderEdge, mutate: (inout SliderSlot) -> Void) {
        model.updateSettings { settings in
            guard let index = settings.layouts.firstIndex(where: { $0.id == layoutID }) else { return }
            switch edge {
            case .left: mutate(&settings.layouts[index].leftSlider)
            case .right: mutate(&settings.layouts[index].rightSlider)
            case .bottom: mutate(&settings.layouts[index].bottomSlider)
            }
        }
    }

    private func binding(for layoutID: UUID, edge: SliderEdge) -> Binding<SliderChoice> {
        Binding(
            get: { SliderChoice(slot(layoutID: layoutID, edge: edge).binding) },
            set: { choice in
                updateSlot(layoutID: layoutID, edge: edge) { $0.binding = choice.binding }
            }
        )
    }

    private func stepBinding(for layoutID: UUID, edge: SliderEdge) -> Binding<Double> {
        Binding(
            get: { slot(layoutID: layoutID, edge: edge).configuration.stepSize },
            set: { value in
                updateSlot(layoutID: layoutID, edge: edge) { $0.configuration.stepSize = value }
            }
        )
    }

    private func invertBinding(for layoutID: UUID, edge: SliderEdge) -> Binding<Bool> {
        Binding(
            get: { slot(layoutID: layoutID, edge: edge).configuration.invert },
            set: { value in
                updateSlot(layoutID: layoutID, edge: edge) { $0.configuration.invert = value }
            }
        )
    }
}

private enum SliderChoice: String, CaseIterable, Identifiable {
    case none, volume, displayBrightness, keyboardBrightness, scroll, zoom
    case switchApps, switchTabs, switchDesktops, undoRedo, mediaScrub, custom

    var id: String { rawValue }

    var title: String {
        binding.displayName
    }

    var binding: SliderBinding {
        switch self {
        case .none: return .none
        case .volume: return .volume
        case .displayBrightness: return .displayBrightness
        case .keyboardBrightness: return .keyboardBrightness
        case .scroll: return .scroll
        case .zoom: return .zoom
        case .switchApps: return .switchApps
        case .switchTabs: return .switchTabs
        case .switchDesktops: return .switchDesktops
        case .undoRedo: return .undoRedo
        case .mediaScrub: return .mediaScrub
        case .custom: return .custom(up: .volumeUp, down: .volumeDown)
        }
    }

    init(_ binding: SliderBinding) {
        switch binding {
        case .none: self = .none
        case .volume: self = .volume
        case .displayBrightness: self = .displayBrightness
        case .keyboardBrightness: self = .keyboardBrightness
        case .scroll: self = .scroll
        case .zoom: self = .zoom
        case .switchApps: self = .switchApps
        case .switchTabs: self = .switchTabs
        case .switchDesktops: self = .switchDesktops
        case .undoRedo: self = .undoRedo
        case .mediaScrub: self = .mediaScrub
        case .custom: self = .custom
        }
    }
}

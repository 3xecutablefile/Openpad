import AppKit
import SwiftUI
import UniformTypeIdentifiers
import OpenPadCore

struct ZonesEditorView: View {
    @EnvironmentObject private var model: AppModel
    @State private var selectedButtonID: UUID?

    var body: some View {
        HSplitView {
            VStack(alignment: .leading, spacing: 12) {
                TrackpadDiagramView(
                    layout: model.currentLayout,
                    selectedZone: Binding(get: { model.selectedZone }, set: { model.selectedZone = $0 })
                )
                .frame(minHeight: 240)
                zoneToggles
                metricsSliders
            }
            .padding(16)
            .frame(minWidth: 320)

            ScrollView {
                editor
                    .padding(16)
            }
            .frame(minWidth: 360)
        }
        .onAppear {
            selectedButtonID = model.currentLayout.buttons.first?.id
        }
        .onChange(of: model.currentLayout.buttons.map(\.id)) { _, ids in
            if let selectedButtonID, ids.contains(selectedButtonID) { return }
            selectedButtonID = ids.first
        }
        .onReceive(NotificationCenter.default.publisher(for: Notification.Name("OpenPadMoveButton"))) { notification in
            guard let id = notification.userInfo?["id"] as? UUID,
                  let to = notification.userInfo?["to"] as? Int,
                  let from = model.currentLayout.buttons.firstIndex(where: { $0.id == id }) else { return }
            moveButton(from: from, to: to)
        }
    }

    private var zoneToggles: some View {
        VStack(alignment: .leading, spacing: 6) {
            Toggle("Left edge", isOn: zoneBinding(\.leftEdge))
            Toggle("Right edge", isOn: zoneBinding(\.rightEdge))
            Toggle("Bottom edge", isOn: zoneBinding(\.bottomEdge))
            Toggle("Top buttons", isOn: zoneBinding(\.topButtons))
            Toggle("Draw pad", isOn: zoneBinding(\.middleDraw))
        }
    }

    private var metricsSliders: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Zone layout / deadzone")
                .font(.headline)
            labeledSlider("Edge width", value: metricBinding(\.edgeWidth), range: 0.06...0.24)
            labeledSlider("Top bar height", value: metricBinding(\.topHeight), range: 0.10...0.30)
            labeledSlider("Bottom bar height", value: metricBinding(\.bottomHeight), range: 0.06...0.24)
        }
    }

    @ViewBuilder
    private var editor: some View {
        switch model.selectedZone {
        case .leftEdge:
            sliderEditor(title: "Left Edge Slider", edge: .left)
        case .rightEdge:
            sliderEditor(title: "Right Edge Slider", edge: .right)
        case .bottomEdge:
            sliderEditor(title: "Bottom Edge Slider", edge: .bottom)
        case .topButtons:
            buttonsEditor
        case .middleDraw:
            Text("Edit shapes in the Shapes section. Draw-pad actions stay bound to each recognized stroke.")
                .foregroundStyle(.secondary)
            Button("Open Shapes") { model.selectedSidebar = .shapes }
        case .none:
            Text("Select a zone to edit.")
                .foregroundStyle(.secondary)
        }
    }

    private var buttonsEditor: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Text("Top Buttons")
                    .font(.title2.weight(.semibold))
                Spacer()
                Button("Add") { addButton() }
                    .disabled(model.currentLayout.buttons.count >= ButtonRow.maximumButtons)
            }
            ForEach(Array(model.currentLayout.buttons.enumerated()), id: \.element.id) { index, button in
                HStack {
                    Button {
                        selectedButtonID = button.id
                    } label: {
                        HStack {
                            Image(systemName: button.symbolName ?? "square")
                            Text(button.label)
                            if !button.isEnabled {
                                Text("Off").font(.caption).foregroundStyle(.secondary)
                            }
                            Spacer()
                        }
                    }
                    .buttonStyle(.plain)
                    Button("Up") { moveButton(index, by: -1) }.disabled(index == 0)
                    Button("Down") { moveButton(index, by: 1) }.disabled(index == model.currentLayout.buttons.count - 1)
                }
                .padding(8)
                .background(selectedButtonID == button.id ? Color.accentColor.opacity(0.12) : Color.clear, in: RoundedRectangle(cornerRadius: 8))
                .onDrag {
                    NSItemProvider(object: button.id.uuidString as NSString)
                }
                .onDrop(of: [.text], delegate: ButtonDropDelegate(targetIndex: index, move: moveButton(from:to:)))
            }

            if let selectedButtonID, let index = model.currentLayout.buttons.firstIndex(where: { $0.id == selectedButtonID }) {
                Divider()
                buttonDetail(index: index)
            }
        }
    }

    private func buttonDetail(index: Int) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            Toggle("Enabled", isOn: buttonEnabledBinding(index))
            TextField("Title / label", text: buttonLabelBinding(index))
            ActionPicker(action: buttonActionBinding(index), onTest: { model.testAction($0) })
            Text("Icon")
                .font(.headline)
            SymbolPicker(symbolName: buttonSymbolBinding(index))
            Text("Tint")
                .font(.headline)
            HStack {
                ForEach(TintPalette.swatches) { swatch in
                    Button {
                        updateButton(index) { $0.tintHex = swatch.hex }
                    } label: {
                        Circle()
                            .fill(TintPalette.color(from: swatch.hex) ?? Color.secondary.opacity(0.3))
                            .frame(width: 18, height: 18)
                            .overlay(Circle().strokeBorder(Color.primary.opacity(model.currentLayout.buttons[index].tintHex == swatch.hex ? 0.8 : 0), lineWidth: 2))
                    }
                    .buttonStyle(.plain)
                    .help(swatch.name)
                }
            }
            if model.currentLayout.buttons.count <= 3 {
                labeledSlider("Relative width", value: buttonWidthBinding(index), range: 0.2...3)
            }
            HStack {
                Button("Duplicate") { duplicateButton(index) }
                    .disabled(model.currentLayout.buttons.count >= ButtonRow.maximumButtons)
                Button("Delete", role: .destructive) { deleteButton(index) }
                    .disabled(model.currentLayout.buttons.count <= 1)
            }
        }
    }

    private func sliderEditor(title: String, edge: SliderEdge) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Text(title).font(.title2.weight(.semibold))
            Picker("Binding", selection: sliderChoiceBinding(edge)) {
                ForEach(SliderChoice.allCases) { choice in
                    Text(choice.title).tag(choice)
                }
            }
            labeledSlider("Step size", value: sliderStepBinding(edge), range: 0.01...0.12)
            Toggle("Invert", isOn: sliderInvertBinding(edge))
            if sliderChoiceBinding(edge).wrappedValue == .custom {
                Text("Custom up action")
                ActionPicker(action: customSliderActionBinding(edge, up: true), onTest: { model.testAction($0) })
                Text("Custom down action")
                ActionPicker(action: customSliderActionBinding(edge, up: false), onTest: { model.testAction($0) })
            }
            Button("Test Up") {
                model.testAction(slot(edge).binding.action(for: 1))
            }
        }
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

    private func zoneBinding(_ keyPath: WritableKeyPath<ZoneEnablement, Bool>) -> Binding<Bool> {
        Binding(
            get: { model.currentLayout.zones[keyPath: keyPath] },
            set: { value in model.updateCurrentLayout { $0.zones[keyPath: keyPath] = value } }
        )
    }

    private func metricBinding(_ keyPath: WritableKeyPath<ZoneMetrics, Double>) -> Binding<Double> {
        Binding(
            get: { model.currentLayout.metrics[keyPath: keyPath] },
            set: { value in model.updateCurrentLayout { $0.metrics[keyPath: keyPath] = value } }
        )
    }

    private func addButton() {
        model.updateCurrentLayout { layout in
            guard layout.buttons.count < ButtonRow.maximumButtons else { return }
            let button = PadButton(label: "Button \(layout.buttons.count + 1)", action: .none)
            layout.buttons.append(button)
            selectedButtonID = button.id
        }
    }

    private func duplicateButton(_ index: Int) {
        model.updateCurrentLayout { layout in
            guard layout.buttons.indices.contains(index), layout.buttons.count < ButtonRow.maximumButtons else { return }
            var copy = layout.buttons[index]
            copy.id = UUID()
            copy.label += " Copy"
            layout.buttons.insert(copy, at: index + 1)
            selectedButtonID = copy.id
        }
    }

    private func deleteButton(_ index: Int) {
        model.updateCurrentLayout { layout in
            guard layout.buttons.indices.contains(index), layout.buttons.count > 1 else { return }
            layout.buttons.remove(at: index)
            selectedButtonID = layout.buttons.first?.id
        }
    }

    private func moveButton(_ index: Int, by offset: Int) {
        moveButton(from: index, to: index + offset)
    }

    private func moveButton(from: Int, to: Int) {
        model.updateCurrentLayout { layout in
            guard layout.buttons.indices.contains(from), layout.buttons.indices.contains(to) else { return }
            let item = layout.buttons.remove(at: from)
            layout.buttons.insert(item, at: to)
        }
    }

    private func updateButton(_ index: Int, mutate: (inout PadButton) -> Void) {
        model.updateCurrentLayout { layout in
            guard layout.buttons.indices.contains(index) else { return }
            mutate(&layout.buttons[index])
        }
    }

    private func buttonLabelBinding(_ index: Int) -> Binding<String> {
        Binding(
            get: { model.currentLayout.buttons.indices.contains(index) ? model.currentLayout.buttons[index].label : "" },
            set: { value in updateButton(index) { $0.label = value } }
        )
    }

    private func buttonActionBinding(_ index: Int) -> Binding<PadAction> {
        Binding(
            get: { model.currentLayout.buttons.indices.contains(index) ? model.currentLayout.buttons[index].action : .none },
            set: { value in updateButton(index) { $0.action = value } }
        )
    }

    private func buttonEnabledBinding(_ index: Int) -> Binding<Bool> {
        Binding(
            get: { model.currentLayout.buttons.indices.contains(index) ? model.currentLayout.buttons[index].isEnabled : true },
            set: { value in updateButton(index) { $0.isEnabled = value } }
        )
    }

    private func buttonSymbolBinding(_ index: Int) -> Binding<String?> {
        Binding(
            get: { model.currentLayout.buttons.indices.contains(index) ? model.currentLayout.buttons[index].symbolName : nil },
            set: { value in updateButton(index) { $0.symbolName = value } }
        )
    }

    private func buttonWidthBinding(_ index: Int) -> Binding<Double> {
        Binding(
            get: { model.currentLayout.buttons.indices.contains(index) ? model.currentLayout.buttons[index].relativeWidth : 1 },
            set: { value in updateButton(index) { $0.relativeWidth = value } }
        )
    }

    private func slot(_ edge: SliderEdge) -> SliderSlot {
        switch edge {
        case .left: return model.currentLayout.leftSlider
        case .right: return model.currentLayout.rightSlider
        case .bottom: return model.currentLayout.bottomSlider
        }
    }

    private func updateSlot(_ edge: SliderEdge, mutate: (inout SliderSlot) -> Void) {
        model.updateCurrentLayout { layout in
            switch edge {
            case .left: mutate(&layout.leftSlider)
            case .right: mutate(&layout.rightSlider)
            case .bottom: mutate(&layout.bottomSlider)
            }
        }
    }

    private func sliderChoiceBinding(_ edge: SliderEdge) -> Binding<SliderChoice> {
        Binding(
            get: { SliderChoice(slot(edge).binding) },
            set: { choice in updateSlot(edge) { $0.binding = choice.binding } }
        )
    }

    private func sliderStepBinding(_ edge: SliderEdge) -> Binding<Double> {
        Binding(
            get: { slot(edge).configuration.stepSize },
            set: { value in updateSlot(edge) { $0.configuration.stepSize = value } }
        )
    }

    private func sliderInvertBinding(_ edge: SliderEdge) -> Binding<Bool> {
        Binding(
            get: { slot(edge).configuration.invert },
            set: { value in updateSlot(edge) { $0.configuration.invert = value } }
        )
    }

    private func customSliderActionBinding(_ edge: SliderEdge, up: Bool) -> Binding<PadAction> {
        Binding(
            get: {
                if case .custom(let upAction, let downAction) = slot(edge).binding {
                    return up ? upAction : downAction
                }
                return up ? .volumeUp : .volumeDown
            },
            set: { value in
                updateSlot(edge) { slot in
                    let currentUp: PadAction
                    let currentDown: PadAction
                    if case .custom(let upAction, let downAction) = slot.binding {
                        currentUp = upAction
                        currentDown = downAction
                    } else {
                        currentUp = .volumeUp
                        currentDown = .volumeDown
                    }
                    slot.binding = up ? .custom(up: value, down: currentDown) : .custom(up: currentUp, down: value)
                }
            }
        )
    }
}

private struct ButtonDropDelegate: DropDelegate {
    let targetIndex: Int
    let move: (Int, Int) -> Void

    func performDrop(info: DropInfo) -> Bool {
        guard let item = info.itemProviders(for: [.text]).first else { return false }
        item.loadItem(forTypeIdentifier: "public.text", options: nil) { data, _ in
            guard let data = data as? Data, let string = String(data: data, encoding: .utf8), let uuid = UUID(uuidString: string) else { return }
            DispatchQueue.main.async {
                // Source index is resolved by the parent through current layout order.
                NotificationCenter.default.post(name: Notification.Name("OpenPadMoveButton"), object: nil, userInfo: ["id": uuid, "to": targetIndex])
            }
        }
        return true
    }
}

private enum SliderChoice: String, CaseIterable, Identifiable {
    case none, volume, displayBrightness, keyboardBrightness, scroll, zoom
    case switchApps, switchTabs, switchDesktops, undoRedo, mediaScrub, custom

    var id: String { rawValue }
    var title: String { binding.displayName }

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

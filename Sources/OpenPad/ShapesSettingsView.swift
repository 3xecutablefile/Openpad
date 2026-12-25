import SwiftUI
import OpenPadCore

struct ShapesSettingsView: View {
    @EnvironmentObject private var model: AppModel
    @State private var trainer = ShapeTrainer()
    @State private var draftStroke: [PadPoint] = []
    @State private var testStroke: [PadPoint] = []
    @State private var testResult = "Draw on the test pad to try recognition."
    @State private var newName = "Custom Shape"
    @State private var newAction: PadAction = .spotlight
    @State private var warningText: String?

    var body: some View {
        HSplitView {
            Form {
                Section("Shapes") {
                    ForEach(model.settings.globalShapes) { shape in
                        HStack {
                            VStack(alignment: .leading) {
                                Text(shape.name)
                                Text(shape.action.displayName)
                                    .font(.caption)
                                    .foregroundStyle(.secondary)
                            }
                            Spacer()
                            if !shape.isBuiltIn {
                                Button("Delete") {
                                    model.updateSettings { settings in
                                        settings.globalShapes.removeAll { $0.id == shape.id }
                                        for index in settings.layouts.indices {
                                            settings.layouts[index].shapes.removeAll { $0.id == shape.id }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Section("Recognition") {
                    Slider(value: thresholdBinding, in: 0.70...0.98) {
                        Text("Confidence threshold")
                    }
                    Text(String(format: "Actions fire only at %.2f or higher. Unrecognized strokes do nothing.", model.settings.recognitionThreshold))
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                Section("Live test") {
                    Text(testResult)
                    DrawingCanvas(points: $testStroke, onEnded: evaluateTestStroke)
                        .frame(height: 160)
                }
            }
            .formStyle(.grouped)

            Form {
                Section("3-stroke trainer") {
                    Text("Draw the same one-stroke shape three times. OpenPad stores all three samples.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Text("Samples: \(trainer.samples.count) / 3")
                    DrawingCanvas(points: $draftStroke, onEnded: recordSample)
                        .frame(height: 180)
                    if let warningText {
                        Text(warningText)
                            .foregroundStyle(.orange)
                    }
                    TextField("Shape name", text: $newName)
                    ActionPicker(action: $newAction)
                    HStack {
                        Button("Reset Samples") {
                            trainer.reset()
                            draftStroke = []
                            warningText = nil
                        }
                        Button("Save Shape") { saveShape() }
                            .disabled(!trainer.isComplete || newName.trimmingCharacters(in: .whitespaces).isEmpty)
                    }
                }
            }
            .formStyle(.grouped)
        }
    }

    private var thresholdBinding: Binding<Double> {
        Binding(
            get: { model.settings.recognitionThreshold },
            set: { value in model.updateSettings { $0.recognitionThreshold = value } }
        )
    }

    private func recordSample(_ points: [PadPoint]) {
        _ = trainer.addSample(points)
        if let warning = trainer.similarityWarning(against: model.settings.globalShapes) {
            warningText = String(format: "This looks close to “%@” (%.2f). Pick a more distinct shape if you can.", warning.shape.name, warning.score)
        } else {
            warningText = nil
        }
        draftStroke = []
    }

    private func saveShape() {
        guard var shape = trainer.makeShape(name: newName, action: newAction) else { return }
        shape.isBuiltIn = false
        model.updateSettings { settings in
            settings.globalShapes.append(shape)
            if let index = settings.layouts.firstIndex(where: { $0.id == settings.defaultLayoutID }) {
                settings.layouts[index].shapes.append(shape)
            }
        }
        trainer.reset()
        warningText = nil
    }

    private func evaluateTestStroke(_ points: [PadPoint]) {
        if let match = ShapeLibrary.match(
            stroke: points,
            shapes: model.settings.globalShapes,
            threshold: model.settings.recognitionThreshold
        ) {
            testResult = String(format: "Matched %@ (%.2f) → %@", match.shape.name, match.score, match.shape.action.displayName)
        } else {
            testResult = "No match — nothing would run."
        }
    }
}

struct DrawingCanvas: View {
    @Binding var points: [PadPoint]
    var onEnded: ([PadPoint]) -> Void

    var body: some View {
        GeometryReader { proxy in
            ZStack {
                RoundedRectangle(cornerRadius: 12)
                    .fill(Color.black.opacity(0.08))
                StrokePreview(points: points)
                    .padding(8)
            }
            .contentShape(Rectangle())
            .gesture(
                DragGesture(minimumDistance: 0)
                    .onChanged { value in
                        let point = PadPoint(
                            x: Double(value.location.x / max(proxy.size.width, 1)),
                            y: Double(1 - value.location.y / max(proxy.size.height, 1))
                        )
                        if points.last?.distance(to: point) ?? 1 > 0.004 {
                            points.append(point)
                        }
                    }
                    .onEnded { _ in
                        onEnded(points)
                    }
            )
        }
    }
}

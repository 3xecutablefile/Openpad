import AppKit
import SwiftUI
import OpenPadCore

struct ShortcutRecorder: View {
    @Binding var keyCode: UInt16
    @Binding var modifiers: ShortcutModifiers
    @State private var recording = false

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack {
                Text(ShortcutFormatting.display(keyCode: keyCode, modifiers: modifiers))
                    .font(.title3.monospaced())
                    .padding(.horizontal, 10)
                    .padding(.vertical, 6)
                    .background(Color.secondary.opacity(0.12), in: RoundedRectangle(cornerRadius: 8))
                Button(recording ? "Press shortcut…" : "Record Shortcut") {
                    recording.toggle()
                }
                .buttonStyle(.borderedProminent)
            }
            HStack {
                Toggle("⌘", isOn: modifierBinding(.command))
                Toggle("⌥", isOn: modifierBinding(.option))
                Toggle("⌃", isOn: modifierBinding(.control))
                Toggle("⇧", isOn: modifierBinding(.shift))
                Toggle("fn", isOn: modifierBinding(.function))
            }
            .toggleStyle(.button)
            if recording {
                Text("Press the shortcut now, including modifiers. Esc cancels.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                ShortcutCaptureView(isRecording: $recording) { code, mods in
                    keyCode = code
                    modifiers = mods
                    recording = false
                }
                .frame(width: 1, height: 1)
            }
        }
    }

    private func modifierBinding(_ flag: ShortcutModifiers) -> Binding<Bool> {
        Binding(
            get: { modifiers.contains(flag) },
            set: { enabled in
                if enabled {
                    modifiers.insert(flag)
                } else {
                    modifiers.remove(flag)
                }
            }
        )
    }
}

private struct ShortcutCaptureView: NSViewRepresentable {
    @Binding var isRecording: Bool
    var onCapture: (UInt16, ShortcutModifiers) -> Void

    func makeNSView(context: Context) -> CaptureNSView {
        let view = CaptureNSView()
        view.onCapture = onCapture
        view.onCancel = { isRecording = false }
        DispatchQueue.main.async {
            view.window?.makeFirstResponder(view)
        }
        return view
    }

    func updateNSView(_ nsView: CaptureNSView, context: Context) {
        nsView.onCapture = onCapture
        nsView.onCancel = { isRecording = false }
        if isRecording {
            DispatchQueue.main.async {
                nsView.window?.makeFirstResponder(nsView)
            }
        }
    }
}

private final class CaptureNSView: NSView {
    var onCapture: ((UInt16, ShortcutModifiers) -> Void)?
    var onCancel: (() -> Void)?

    override var acceptsFirstResponder: Bool { true }

    override func keyDown(with event: NSEvent) {
        if event.keyCode == 53 {
            onCancel?()
            return
        }
        var modifiers: ShortcutModifiers = []
        if event.modifierFlags.contains(.command) { modifiers.insert(.command) }
        if event.modifierFlags.contains(.option) { modifiers.insert(.option) }
        if event.modifierFlags.contains(.control) { modifiers.insert(.control) }
        if event.modifierFlags.contains(.shift) { modifiers.insert(.shift) }
        if event.modifierFlags.contains(.function) { modifiers.insert(.function) }
        onCapture?(event.keyCode, modifiers)
    }
}

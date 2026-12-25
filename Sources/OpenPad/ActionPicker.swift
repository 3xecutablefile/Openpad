import AppKit
import SwiftUI
import UniformTypeIdentifiers
import OpenPadCore

struct ActionPicker: View {
    @Binding var action: PadAction
    @State private var customKind: CustomKind = .shortcut
    @State private var keyCode: String = "0"
    @State private var typedText: String = ""
    @State private var shortcutName: String = ""
    @State private var urlString: String = "https://"
    @State private var command = true
    @State private var option = false
    @State private var control = false
    @State private var shift = false

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Picker("Action", selection: catalogSelection) {
                Text("None").tag("none")
                ForEach(ActionCategory.allCases, id: \.self) { category in
                    Section(category.rawValue) {
                        ForEach(ActionCatalog.items.filter { $0.category == category }) { item in
                            Text(item.title).tag(item.id)
                        }
                    }
                }
                Text("Custom…").tag("custom")
            }
            if catalogSelection.wrappedValue == "custom" {
                customEditor
            }
            Text(action.displayName)
                .font(.caption)
                .foregroundStyle(.secondary)
        }
    }

    private var catalogSelection: Binding<String> {
        Binding(
            get: {
                if case .none = action { return "none" }
                if let match = ActionCatalog.items.first(where: { $0.action == action }) {
                    return match.id
                }
                return "custom"
            },
            set: { newValue in
                if newValue == "none" {
                    action = .none
                } else if newValue == "custom" {
                    action = .keyboardShortcut(keyCode: 0, modifiers: .command)
                } else if let item = ActionCatalog.items.first(where: { $0.id == newValue }) {
                    action = item.action
                }
            }
        )
    }

    @ViewBuilder
    private var customEditor: some View {
        Picker("Custom type", selection: $customKind) {
            ForEach(CustomKind.allCases) { kind in
                Text(kind.title).tag(kind)
            }
        }
        switch customKind {
        case .shortcut:
            HStack {
                Toggle("⌘", isOn: $command)
                Toggle("⌥", isOn: $option)
                Toggle("⌃", isOn: $control)
                Toggle("⇧", isOn: $shift)
            }
            TextField("Key code", text: $keyCode)
            Button("Apply Shortcut") {
                var modifiers: ShortcutModifiers = []
                if command { modifiers.insert(.command) }
                if option { modifiers.insert(.option) }
                if control { modifiers.insert(.control) }
                if shift { modifiers.insert(.shift) }
                action = .keyboardShortcut(keyCode: UInt16(keyCode) ?? 0, modifiers: modifiers)
            }
        case .text:
            TextField("Text snippet", text: $typedText)
            Button("Apply Text") { action = .typeText(typedText) }
        case .appleShortcut:
            TextField("Shortcut name", text: $shortcutName)
            Button("Apply Shortcut") { action = .runShortcut(name: shortcutName) }
        case .url:
            TextField("URL", text: $urlString)
            Button("Apply URL") { action = .openURL(urlString) }
        case .application:
            Button("Choose Application…") { pickApplication() }
        case .file:
            Button("Choose File…") { pickPath(folders: false) }
        case .folder:
            Button("Choose Folder…") { pickPath(folders: true) }
        }
    }

    private func pickApplication() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.application]
        panel.directoryURL = URL(fileURLWithPath: "/Applications")
        if panel.runModal() == .OK, let url = panel.url {
            let bundle = Bundle(url: url)
            action = .openApplication(
                bundleIdentifier: bundle?.bundleIdentifier ?? url.deletingPathExtension().lastPathComponent,
                name: url.deletingPathExtension().lastPathComponent
            )
        }
    }

    private func pickPath(folders: Bool) {
        let panel = NSOpenPanel()
        panel.canChooseFiles = !folders
        panel.canChooseDirectories = folders
        if panel.runModal() == .OK, let url = panel.url {
            action = folders ? .openFolder(path: url.path) : .openFile(path: url.path)
        }
    }
}

private enum CustomKind: String, CaseIterable, Identifiable {
    case shortcut, text, appleShortcut, url, application, file, folder
    var id: String { rawValue }
    var title: String {
        switch self {
        case .shortcut: return "Keyboard Shortcut"
        case .text: return "Type Text"
        case .appleShortcut: return "Apple Shortcut"
        case .url: return "Open URL"
        case .application: return "Open Application"
        case .file: return "Open File"
        case .folder: return "Open Folder"
        }
    }
}

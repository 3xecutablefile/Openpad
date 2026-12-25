import AppKit
import SwiftUI
import UniformTypeIdentifiers
import OpenPadCore

struct ActionPicker: View {
    @Binding var action: PadAction
    var onTest: ((PadAction) -> Void)? = nil

    @State private var kind: ActionKind = .system
    @State private var keyCode: UInt16 = 0
    @State private var modifiers: ShortcutModifiers = .command
    @State private var typedText = ""
    @State private var shortcutName = ""
    @State private var urlString = "https://"
    @State private var urlError: String?
    @State private var appPath = ""
    @State private var bundleID = ""
    @State private var appName = ""
    @State private var shellCommand = ""
    @State private var systemAction: PadAction = .playPause

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Picker("Action type", selection: $kind) {
                ForEach(ActionKind.allCases) { item in
                    Text(item.title).tag(item)
                }
            }
            .onChange(of: kind) { _, newValue in
                applyKind(newValue)
            }

            switch kind {
            case .none:
                Text("This control does nothing.")
                    .foregroundStyle(.secondary)
            case .system:
                Picker("System / Media", selection: $systemAction) {
                    ForEach(ActionCatalog.items) { item in
                        Text(item.title).tag(item.action)
                    }
                }
                .onChange(of: systemAction) { _, newValue in
                    action = newValue
                }
            case .shortcut:
                ShortcutRecorder(keyCode: $keyCode, modifiers: $modifiers)
                    .onChange(of: keyCode) { _, _ in
                        action = .keyboardShortcut(keyCode: keyCode, modifiers: modifiers)
                    }
                    .onChange(of: modifiers) { _, _ in
                        action = .keyboardShortcut(keyCode: keyCode, modifiers: modifiers)
                    }
            case .application:
                HStack {
                    Button("Choose Application…") { pickApplication() }
                    Text(appName.isEmpty ? "No app selected" : appName)
                        .foregroundStyle(.secondary)
                }
                TextField("Bundle identifier", text: $bundleID)
                    .onChange(of: bundleID) { _, value in
                        action = .openApplication(bundleIdentifier: value, name: appName.isEmpty ? value : appName)
                    }
                TextField("App path (optional)", text: $appPath)
            case .url:
                TextField("https://", text: $urlString)
                    .onChange(of: urlString) { _, value in
                        if URLValidation.isValid(value) {
                            urlError = nil
                            action = .openURL(value)
                        } else {
                            urlError = "Enter a valid http or https URL."
                        }
                    }
                if let urlError {
                    Text(urlError).font(.caption).foregroundStyle(.orange)
                }
            case .shell:
                TextField("Shell command", text: $shellCommand)
                    .onChange(of: shellCommand) { _, value in
                        action = .runShellCommand(value)
                    }
            case .text:
                TextField("Text snippet", text: $typedText)
                    .onChange(of: typedText) { _, value in
                        action = .typeText(value)
                    }
            case .appleShortcut:
                TextField("Shortcut name", text: $shortcutName)
                    .onChange(of: shortcutName) { _, value in
                        action = .runShortcut(name: value)
                    }
            case .file:
                Button("Choose File…") { pickPath(folders: false) }
            case .folder:
                Button("Choose Folder…") { pickPath(folders: true) }
            }

            HStack {
                Text(action.displayName)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                Spacer()
                if let onTest {
                    Button("Test") { onTest(action) }
                }
            }
        }
        .onAppear(perform: syncFromAction)
        .onChange(of: action) { _, _ in
            syncFromAction()
        }
    }

    private func syncFromAction() {
        switch action {
        case .none:
            kind = .none
        case .keyboardShortcut(let code, let mods):
            kind = .shortcut
            keyCode = code
            modifiers = mods
        case .openApplication(let bundle, let name):
            kind = .application
            bundleID = bundle
            appName = name
        case .openURL(let value):
            kind = .url
            urlString = value
        case .runShellCommand(let command):
            kind = .shell
            shellCommand = command
        case .typeText(let text):
            kind = .text
            typedText = text
        case .runShortcut(let name):
            kind = .appleShortcut
            shortcutName = name
        case .openFile:
            kind = .file
        case .openFolder:
            kind = .folder
        default:
            kind = .system
            systemAction = action
        }
    }

    private func applyKind(_ newValue: ActionKind) {
        switch newValue {
        case .none: action = .none
        case .system: action = systemAction
        case .shortcut: action = .keyboardShortcut(keyCode: keyCode, modifiers: modifiers)
        case .application:
            action = .openApplication(bundleIdentifier: bundleID.isEmpty ? "com.apple.Notes" : bundleID, name: appName.isEmpty ? "Notes" : appName)
        case .url: action = .openURL(urlString)
        case .shell: action = .runShellCommand(shellCommand)
        case .text: action = .typeText(typedText)
        case .appleShortcut: action = .runShortcut(name: shortcutName)
        case .file, .folder: break
        }
    }

    private func pickApplication() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.application]
        panel.directoryURL = URL(fileURLWithPath: "/Applications")
        panel.canChooseFiles = true
        panel.canChooseDirectories = false
        if panel.runModal() == .OK, let url = panel.url {
            let bundle = Bundle(url: url)
            appPath = url.path
            appName = url.deletingPathExtension().lastPathComponent
            bundleID = bundle?.bundleIdentifier ?? appName
            action = .openApplication(bundleIdentifier: bundleID, name: appName)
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

private enum ActionKind: String, CaseIterable, Identifiable {
    case none, system, shortcut, application, url, shell, text, appleShortcut, file, folder
    var id: String { rawValue }
    var title: String {
        switch self {
        case .none: return "None"
        case .system: return "System / Media Action"
        case .shortcut: return "Keyboard Shortcut"
        case .application: return "Open Application"
        case .url: return "Open URL"
        case .shell: return "Run Shell Command"
        case .text: return "Type Text"
        case .appleShortcut: return "Apple Shortcut"
        case .file: return "Open File"
        case .folder: return "Open Folder"
        }
    }
}

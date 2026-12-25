import AppKit
import SwiftUI
import UniformTypeIdentifiers
import OpenPadCore

struct BackupDiagnosticsView: View {
    @EnvironmentObject private var model: AppModel
    @State private var confirmReset = false
    @State private var memoryText = "—"

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            Text("Backup & Diagnostics")
                .font(.largeTitle.weight(.semibold))

            HStack {
                Button("Export Config (.json)…") { exportConfig() }
                Button("Import Config (.json)…") { importConfig() }
                Button("Reset to Defaults…", role: .destructive) { confirmReset = true }
            }

            LabeledContent("Version", value: AppVersion.display)
            LabeledContent("Memory (RSS)", value: memoryText)
            LabeledContent("Permission", value: model.permissionTrusted ? "Granted" : "Not granted")
            LabeledContent("Event tap", value: model.eventTapActive ? "Live" : "Inactive")
            if let lastError = model.lastError {
                Text(lastError).foregroundStyle(.orange)
            }

            HStack {
                Text("Activity Log")
                    .font(.title2.weight(.semibold))
                Spacer()
                Button("Clear") { model.clearActivityLog() }
            }
            Text("Last 50 triggers, actions, and errors. Kept in memory only.")
                .font(.caption)
                .foregroundStyle(.secondary)

            List(model.activityLog.entries.reversed()) { entry in
                HStack(alignment: .top) {
                    Text(entry.kind.rawValue.uppercased())
                        .font(.caption.weight(.semibold))
                        .frame(width: 64, alignment: .leading)
                        .foregroundStyle(color(for: entry.kind))
                    VStack(alignment: .leading) {
                        Text(entry.message)
                        Text(entry.date.formatted(date: .omitted, time: .standard))
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                }
            }
        }
        .padding(20)
        .onAppear(perform: refreshMemory)
        .alert("Reset OpenPad to defaults?", isPresented: $confirmReset) {
            Button("Cancel", role: .cancel) {}
            Button("Reset", role: .destructive) { model.resetToDefaults() }
        } message: {
            Text("This replaces layouts, presets, and settings with the factory configuration.")
        }
    }

    private func refreshMemory() {
        memoryText = String(format: "%.1f MB", MemoryInfo.residentMegabytes())
    }

    private func color(for kind: ActivityLogEntry.Kind) -> Color {
        switch kind {
        case .trigger: return .blue
        case .action: return .green
        case .error: return .orange
        case .info: return .secondary
        }
    }

    private func exportConfig() {
        let panel = NSSavePanel()
        panel.allowedContentTypes = [.json]
        panel.nameFieldStringValue = "OpenPad-config.json"
        if panel.runModal() == .OK, let url = panel.url {
            model.exportConfig(to: url)
        }
    }

    private func importConfig() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.json]
        if panel.runModal() == .OK, let url = panel.url {
            model.importConfig(from: url)
        }
    }
}

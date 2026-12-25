import AppKit
import Combine
import Foundation
import OpenPadCore

final class AppModel: ObservableObject {
    @Published var settings: AppSettings
    @Published var hud = HUDState.hidden
    @Published var permissionTrusted = Permissions.isTrusted
    @Published var trackpadAvailable = true
    @Published var lastError: String?

    let engine: PadEngine
    private let trackpad = MultitouchSupportProvider()
    private let eventTap = EventTapController()
    private let hudController = HUDController()
    private var suppressPointer = false
    private var workspaceObserver: NSObjectProtocol?
    private var permissionTimer: Timer?

    init(settings: AppSettings = SettingsStore.load()) {
        self.settings = settings
        self.engine = PadEngine(settings: settings)
    }

    var currentLayoutName: String {
        engine.currentLayout.name
    }

    func start() {
        SettingsStore.save(settings)
        applyRuntimeSettings()
        trackpad.onFrame = { [weak self] frame in
            DispatchQueue.main.async {
                self?.handle(frame: frame)
            }
        }
        do {
            try trackpad.start()
            trackpadAvailable = true
        } catch {
            trackpadAvailable = false
            lastError = "Could not start raw trackpad input. Connect a built-in or Magic Trackpad."
        }

        eventTap.shouldSuppressPointer = { [weak self] in
            self?.suppressPointer ?? false
        }
        eventTap.onModifierFlags = { [weak self] flags in
            self?.handleModifierFlags(flags)
        }
        eventTap.start()

        workspaceObserver = NSWorkspace.shared.notificationCenter.addObserver(
            forName: NSWorkspace.didActivateApplicationNotification,
            object: nil,
            queue: .main
        ) { [weak self] notification in
            let app = notification.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication
            self?.engine.setFrontmostBundleIdentifier(app?.bundleIdentifier)
            self?.objectWillChange.send()
        }
        engine.setFrontmostBundleIdentifier(NSWorkspace.shared.frontmostApplication?.bundleIdentifier)

        if !Permissions.isTrusted {
            Permissions.promptIfNeeded()
        }
        permissionTimer = Timer.scheduledTimer(withTimeInterval: 1.5, repeats: true) { [weak self] _ in
            self?.permissionTrusted = Permissions.isTrusted
        }
    }

    func stop() {
        trackpad.stop()
        eventTap.stop()
        permissionTimer?.invalidate()
        if let workspaceObserver {
            NSWorkspace.shared.notificationCenter.removeObserver(workspaceObserver)
        }
        SettingsStore.save(settings)
    }

    func updateSettings(_ mutate: (inout AppSettings) -> Void) {
        mutate(&settings)
        persistAndApply()
    }

    func persistAndApply() {
        SettingsStore.save(settings)
        applyRuntimeSettings()
        objectWillChange.send()
    }

    func togglePaused() {
        settings.paused.toggle()
        persistAndApply()
    }

    func applyPreset(_ preset: LayoutPreset) {
        var layout = preset.makeLayout()
        if let index = settings.layouts.firstIndex(where: { $0.presetIdentifier == preset.id }) {
            layout.id = settings.layouts[index].id
            settings.layouts[index] = layout
        } else {
            settings.layouts.append(layout)
        }
        settings.defaultLayoutID = layout.id
        persistAndApply()
    }

    func importLayout(from url: URL) {
        do {
            let data = try Data(contentsOf: url)
            var layout = try LayoutCodec.importLayout(from: data)
            layout.id = UUID()
            settings.layouts.append(layout)
            persistAndApply()
        } catch {
            lastError = "Could not import layout: \(error.localizedDescription)"
        }
    }

    func exportLayout(_ layout: PadLayout, to url: URL) {
        do {
            let data = try LayoutCodec.exportLayout(layout)
            try data.write(to: url, options: .atomic)
        } catch {
            lastError = "Could not export layout: \(error.localizedDescription)"
        }
    }

    private func applyRuntimeSettings() {
        engine.updateSettings(settings)
        LaunchAtLogin.setEnabled(settings.launchAtLogin)
        if settings.paused {
            suppressPointer = false
            hudController.update(.hidden, position: settings.hudPosition)
        }
    }

    private func handleModifierFlags(_ flags: UInt64) {
        let held = settings.triggerKey.isHeld(in: flags)
        if held != engine.triggerHeld {
            let output = engine.setTriggerHeld(held)
            apply(output)
        }
    }

    private func handle(frame: TrackpadFrame) {
        let output = engine.handleFrame(frame)
        apply(output)
    }

    private func apply(_ output: PadEngineOutput) {
        suppressPointer = output.suppressPointer && !settings.paused
        if output.hapticTick {
            Haptics.tick()
        }
        for action in output.actions {
            ActionExecutor.perform(action)
        }
        hud = output.hud
        hudController.update(output.hud, position: settings.hudPosition)
    }
}

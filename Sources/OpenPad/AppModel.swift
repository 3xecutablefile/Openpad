import AppKit
import Combine
import Foundation
import OpenPadCore

final class AppModel: ObservableObject {
    @Published var settings: AppSettings
    @Published var hud = HUDState.hidden
    @Published var permissionTrusted = Permissions.isTrusted
    @Published var eventTapActive = false
    @Published var trackpadAvailable = true
    @Published var lastError: String?
    @Published var activityLog = ActivityLog()
    @Published var selectedSidebar: MainSidebarItem? = .overview
    @Published var selectedZone: PadZone = .topButtons

    let engine: PadEngine
    private let trackpad = MultitouchSupportProvider()
    private let eventTap = EventTapController()
    private let hudController = HUDController()
    private var suppressPointer = false
    private var freezeCursor = false
    private var workspaceObserver: NSObjectProtocol?
    private var permissionTimer: Timer?
    private var becomeActiveObserver: NSObjectProtocol?
    private var terminateObserver: NSObjectProtocol?
    private var confirmationClearWork: DispatchWorkItem?
    private var triggerGate = TriggerGate()

    init(settings: AppSettings = SettingsStore.load()) {
        self.settings = settings
        self.engine = PadEngine(settings: settings)
        self.triggerGate.mode = settings.triggerMode
    }

    var currentLayoutName: String {
        engine.currentLayout.name
    }

    var currentLayout: PadLayout {
        engine.currentLayout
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
            log(.info, "Trackpad input started")
        } catch {
            trackpadAvailable = false
            lastError = "Could not start raw trackpad input. Connect a built-in or Magic Trackpad."
            log(.error, lastError ?? "Trackpad unavailable")
        }

        eventTap.shouldSuppressPointer = { [weak self] in
            self?.suppressPointer ?? false
        }
        eventTap.shouldFreezeCursor = { [weak self] in
            self?.freezeCursor ?? false
        }
        eventTap.isPadActive = { [weak self] in
            guard let self else { return false }
            return self.engine.triggerHeld && !self.settings.paused
        }
        eventTap.onModifierFlags = { [weak self] flags in
            self?.handleModifierFlags(flags)
        }
        eventTap.onEscape = { [weak self] in
            self?.deactivateFromEscape()
        }
        eventTap.start()
        eventTapActive = eventTap.isTapActive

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

        becomeActiveObserver = NotificationCenter.default.addObserver(
            forName: NSApplication.didBecomeActiveNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.recheckPermission()
        }

        terminateObserver = NotificationCenter.default.addObserver(
            forName: NSApplication.willTerminateNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.releaseCursorAndPad()
        }

        if !Permissions.isTrusted {
            Permissions.promptIfNeeded()
        }
        permissionTimer = Timer.scheduledTimer(withTimeInterval: 1.5, repeats: true) { [weak self] _ in
            self?.recheckPermission()
        }
        log(.info, "OpenPad ready")
    }

    func stop() {
        releaseCursorAndPad()
        trackpad.stop()
        eventTap.stop()
        eventTapActive = false
        permissionTimer?.invalidate()
        confirmationClearWork?.cancel()
        if let workspaceObserver {
            NSWorkspace.shared.notificationCenter.removeObserver(workspaceObserver)
        }
        if let becomeActiveObserver {
            NotificationCenter.default.removeObserver(becomeActiveObserver)
        }
        if let terminateObserver {
            NotificationCenter.default.removeObserver(terminateObserver)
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
        log(.info, settings.paused ? "OpenPad paused" : "OpenPad enabled")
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
        log(.info, "Applied preset \(preset.name)")
    }

    func applyCustomPreset(_ preset: CustomPreset) {
        var layout = preset.layout
        if let index = settings.layouts.firstIndex(where: { $0.id == settings.defaultLayoutID }) {
            layout.id = settings.layouts[index].id
            settings.layouts[index] = layout
        } else {
            settings.layouts.append(layout)
            settings.defaultLayoutID = layout.id
        }
        persistAndApply()
        log(.info, "Applied custom preset \(preset.name)")
    }

    func saveCurrentAsCustomPreset(name: String) {
        let preset = CustomPresetLibrary.saveCurrent(name: name, from: settings)
        settings.customPresets.append(preset)
        persistAndApply()
        log(.info, "Saved custom preset \(name)")
    }

    func importLayout(from url: URL) {
        do {
            let data = try Data(contentsOf: url)
            var layout = try LayoutCodec.importLayout(from: data)
            layout.id = UUID()
            settings.layouts.append(layout)
            persistAndApply()
            log(.info, "Imported layout \(layout.name)")
        } catch {
            lastError = "Could not import layout: \(error.localizedDescription)"
            log(.error, lastError ?? "Import failed")
        }
    }

    func exportLayout(_ layout: PadLayout, to url: URL) {
        do {
            let data = try LayoutCodec.exportLayout(layout)
            try data.write(to: url, options: .atomic)
            log(.info, "Exported layout \(layout.name)")
        } catch {
            lastError = "Could not export layout: \(error.localizedDescription)"
            log(.error, lastError ?? "Export failed")
        }
    }

    func importConfig(from url: URL) {
        do {
            let data = try Data(contentsOf: url)
            settings = try ConfigArchive.importSettings(from: data)
            persistAndApply()
            log(.info, "Imported configuration")
        } catch {
            lastError = "Could not import config: \(error.localizedDescription)"
            log(.error, lastError ?? "Config import failed")
        }
    }

    func exportConfig(to url: URL) {
        do {
            let data = try ConfigArchive.export(settings)
            try data.write(to: url, options: .atomic)
            log(.info, "Exported configuration")
        } catch {
            lastError = "Could not export config: \(error.localizedDescription)"
            log(.error, lastError ?? "Config export failed")
        }
    }

    func resetToDefaults() {
        settings = PresetCatalog.factorySettings()
        persistAndApply()
        log(.info, "Reset to defaults")
    }

    func recheckPermission() {
        permissionTrusted = Permissions.isTrusted
        if permissionTrusted {
            eventTap.ensureTapRunning()
        }
        eventTapActive = eventTap.isTapActive
    }

    func requestPermission() {
        Permissions.promptIfNeeded()
        Permissions.openSystemSettings()
        recheckPermission()
    }

    func testAction(_ action: PadAction) {
        ActionExecutor.perform(action)
        log(.action, "Tested \(action.displayName)")
    }

    func clearActivityLog() {
        activityLog.clear()
        objectWillChange.send()
    }

    func updateCurrentLayout(_ mutate: (inout PadLayout) -> Void) {
        updateSettings { settings in
            let layoutID = engine.currentLayout.id
            guard let index = settings.layouts.firstIndex(where: { $0.id == layoutID })
                    ?? settings.layouts.firstIndex(where: { $0.id == settings.defaultLayoutID }) else { return }
            mutate(&settings.layouts[index])
        }
    }

    private func applyRuntimeSettings() {
        engine.updateSettings(settings)
        triggerGate.mode = settings.triggerMode
        LaunchAtLogin.setEnabled(settings.launchAtLogin)
        if settings.paused {
            suppressPointer = false
            setCursorFrozen(false)
            hudController.update(.hidden, position: settings.hudPosition, opacity: settings.hudOpacity, scale: settings.hudScale)
        } else if engine.triggerHeld {
            setCursorFrozen(settings.freezeCursorWhileActive)
        } else {
            setCursorFrozen(false)
        }
        WindowCoordinator.shared.applyActivationPolicy(windowVisible: WindowCoordinator.shared.mainWindowVisible, settings: settings)
    }

    private func handleModifierFlags(_ flags: UInt64) {
        let held = settings.triggerKey.isHeld(in: flags)
        let active = triggerGate.update(modifierHeld: held)
        if active != engine.triggerHeld {
            let output = engine.setTriggerHeld(active)
            log(.trigger, active ? "Pad activated" : "Pad released")
            apply(output)
        }
    }

    private func deactivateFromEscape() {
        guard engine.triggerHeld || triggerGate.padActive else {
            setCursorFrozen(false)
            return
        }
        triggerGate.forceDeactivate()
        let output = engine.setTriggerHeld(false)
        log(.trigger, "Pad cancelled with Escape")
        apply(output)
    }

    private func releaseCursorAndPad() {
        triggerGate.reset()
        if engine.triggerHeld {
            _ = engine.setTriggerHeld(false)
        }
        suppressPointer = false
        setCursorFrozen(false)
        hudController.update(.hidden, position: settings.hudPosition, opacity: settings.hudOpacity, scale: settings.hudScale)
    }

    private func setCursorFrozen(_ frozen: Bool) {
        freezeCursor = frozen && !settings.paused
        if freezeCursor {
            if !eventTap.isTapActive {
                eventTap.ensureTapRunning()
            }
            eventTapActive = eventTap.isTapActive
            CursorFreeze.freeze()
        } else {
            CursorFreeze.restore()
        }
    }

    private func handle(frame: TrackpadFrame) {
        let output = engine.handleFrame(frame)
        apply(output)
    }

    private func apply(_ output: PadEngineOutput) {
        let padActive = engine.triggerHeld && !settings.paused
        setCursorFrozen(padActive && settings.freezeCursorWhileActive)
        suppressPointer = !settings.paused && (output.suppressPointer || (padActive && settings.freezeCursorWhileActive))
        var hudState = output.hud
        let fired = output.actions.contains { $0 != .none }
        if fired {
            hudState.confirmationFlash = true
            Haptics.confirm()
        } else if output.hapticTick {
            Haptics.tick()
        }
        for action in output.actions {
            ActionExecutor.perform(action)
            if action != .none {
                log(.action, action.displayName)
            }
        }
        hud = hudState
        hudController.update(hudState, position: settings.hudPosition, opacity: settings.hudOpacity, scale: settings.hudScale)
        if fired {
            confirmationClearWork?.cancel()
            let work = DispatchWorkItem { [weak self] in
                guard let self else { return }
                var cleared = self.hud
                cleared.confirmationFlash = false
                self.hud = cleared
                self.hudController.update(cleared, position: self.settings.hudPosition, opacity: self.settings.hudOpacity, scale: self.settings.hudScale)
            }
            confirmationClearWork = work
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.28, execute: work)
        }
    }

    private func log(_ kind: ActivityLogEntry.Kind, _ message: String) {
        activityLog.append(kind: kind, message: message)
        objectWillChange.send()
    }
}

enum MainSidebarItem: String, CaseIterable, Identifiable, Hashable {
    case overview
    case zones
    case presets
    case shapes
    case layouts
    case appearance
    case backup

    var id: String { rawValue }

    var title: String {
        switch self {
        case .overview: return "Overview"
        case .zones: return "Zones & Actions"
        case .presets: return "Presets"
        case .shapes: return "Shapes"
        case .layouts: return "Layouts & Apps"
        case .appearance: return "Trigger & Appearance"
        case .backup: return "Backup & Diagnostics"
        }
    }

    var symbol: String {
        switch self {
        case .overview: return "rectangle.and.hand.point.up.left"
        case .zones: return "square.split.2x2"
        case .presets: return "square.stack.3d.up"
        case .shapes: return "scribble"
        case .layouts: return "rectangle.3.group"
        case .appearance: return "slider.horizontal.3"
        case .backup: return "externaldrive"
        }
    }
}

import AppKit
import Darwin
import OpenPadCore

final class WindowCoordinator {
    static let shared = WindowCoordinator()
    static let openMainWindow = Notification.Name("OpenPadOpenMainWindow")

    var mainWindowVisible = false

    func showMainWindow() {
        NSApp.setActivationPolicy(.regular)
        NSApp.activate(ignoringOtherApps: true)
        if let window = NSApp.windows.first(where: { $0.title == "OpenPad" && $0.isVisible || $0.title == "OpenPad" }) {
            window.makeKeyAndOrderFront(nil)
            mainWindowVisible = true
            return
        }
        NotificationCenter.default.post(name: Self.openMainWindow, object: nil)
        mainWindowVisible = true
    }

    func mainWindowDidAppear() {
        mainWindowVisible = true
        NSApp.setActivationPolicy(.regular)
        NSApp.activate(ignoringOtherApps: true)
    }

    func mainWindowDidClose(settings: AppSettings) {
        mainWindowVisible = false
        applyActivationPolicy(windowVisible: false, settings: settings)
    }

    func applyActivationPolicy(windowVisible: Bool, settings: AppSettings) {
        if windowVisible {
            if NSApp.activationPolicy() != .regular {
                NSApp.setActivationPolicy(.regular)
            }
            return
        }
        switch settings.closeWindowBehavior {
        case .keepInDock:
            if NSApp.activationPolicy() != .regular {
                NSApp.setActivationPolicy(.regular)
            }
        case .menuBarOnly:
            if NSApp.activationPolicy() != .accessory {
                NSApp.setActivationPolicy(.accessory)
            }
        }
    }
}

enum MemoryInfo {
    static func residentMegabytes() -> Double {
        var info = mach_task_basic_info()
        var count = mach_msg_type_number_t(MemoryLayout<mach_task_basic_info>.size / MemoryLayout<natural_t>.size)
        let result = withUnsafeMutablePointer(to: &info) { pointer in
            pointer.withMemoryRebound(to: integer_t.self, capacity: Int(count)) { rebound in
                task_info(mach_task_self_, task_flavor_t(MACH_TASK_BASIC_INFO), rebound, &count)
            }
        }
        guard result == KERN_SUCCESS else { return 0 }
        return Double(info.resident_size) / 1_048_576
    }
}

enum AppVersion {
    static var display: String {
        let short = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "0.2.2"
        let build = Bundle.main.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? "4"
        return "\(short) (\(build))"
    }
}

import AppKit
import ApplicationServices
import Foundation

enum PermissionPane: String {
    case accessibility = "Accessibility"
    case deviceControl = "Device Control and Data Access"
    case systemProtection = "System & App Protection Override"

    static func current() -> PermissionPane {
        let version = ProcessInfo.processInfo.operatingSystemVersion
        if version.majorVersion > 27 || (version.majorVersion == 27 && version.minorVersion >= 3) {
            return .systemProtection
        }
        if version.majorVersion >= 27 {
            return .deviceControl
        }
        return .accessibility
    }
}

enum Permissions {
    static var isTrusted: Bool {
        AXIsProcessTrusted()
    }

    static func promptIfNeeded() {
        let options = [kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String: true] as CFDictionary
        _ = AXIsProcessTrustedWithOptions(options)
    }

    static func openSystemSettings() {
        let candidates = [
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility",
            "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_Accessibility"
        ]
        for candidate in candidates {
            if let url = URL(string: candidate), NSWorkspace.shared.open(url) {
                return
            }
        }
        NSWorkspace.shared.open(URL(fileURLWithPath: "/System/Applications/System Settings.app"))
    }

    static var guidance: String {
        switch PermissionPane.current() {
        case .accessibility:
            return """
            On macOS 14–26, open System Settings → Privacy & Security → Accessibility and enable OpenPad. \
            This lets OpenPad freeze the pointer, hide clicks, and send keyboard shortcuts while the pad is active.
            """
        case .deviceControl:
            return """
            On macOS 27.0–27.2, open System Settings → Device Control and Data Access and enable OpenPad. \
            Apple renamed the old Accessibility list; the permission still covers event taps and synthetic shortcuts.
            """
        case .systemProtection:
            return """
            On macOS 27.3 and later, open System Settings → Privacy & Security → System & App Protection Override \
            and enable OpenPad. Apps that modify input or post events are listed there. Allow it only if you trust this build.
            """
        }
    }
}

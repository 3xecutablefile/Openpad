import AppKit
import CoreGraphics
import Foundation
import OpenPadCore

enum ActionExecutor {
    static func perform(_ action: PadAction) {
        switch action {
        case .none:
            break
        case .playPause:
            SystemControls.playPause()
        case .nextTrack:
            SystemControls.nextTrack()
        case .previousTrack:
            SystemControls.previousTrack()
        case .volumeUp:
            SystemControls.nudgeVolume(0.0625)
        case .volumeDown:
            SystemControls.nudgeVolume(-0.0625)
        case .volumeSet(let value):
            SystemControls.setVolume(Float(value))
        case .mute:
            SystemControls.toggleMute()
        case .brightnessUp:
            SystemControls.nudgeBrightness(0.0625)
        case .brightnessDown:
            SystemControls.nudgeBrightness(-0.0625)
        case .brightnessSet(let value):
            SystemControls.setBrightness(Float(value))
        case .keyboardBrightnessUp:
            SystemControls.nudgeKeyboardBrightness(true)
        case .keyboardBrightnessDown:
            SystemControls.nudgeKeyboardBrightness(false)
        case .sleepDisplay:
            run("/usr/bin/pmset", ["displaysleepnow"])
        case .lockScreen:
            postShortcut(keyCode: 12, modifiers: [.command, .control])
        case .screenshot:
            postShortcut(keyCode: 21, modifiers: [.command, .shift])
        case .missionControl:
            NSWorkspace.shared.open(URL(fileURLWithPath: "/System/Applications/Mission Control.app"))
        case .appWindows:
            postShortcut(keyCode: 125, modifiers: .control)
        case .showDesktop:
            postShortcut(keyCode: 103, modifiers: .function)
        case .spotlight:
            postShortcut(keyCode: 49, modifiers: .command)
        case .copy:
            postShortcut(keyCode: 8, modifiers: .command)
        case .paste:
            postShortcut(keyCode: 9, modifiers: .command)
        case .cut:
            postShortcut(keyCode: 7, modifiers: .command)
        case .undo:
            postShortcut(keyCode: 6, modifiers: .command)
        case .redo:
            postShortcut(keyCode: 6, modifiers: [.command, .shift])
        case .selectAll:
            postShortcut(keyCode: 0, modifiers: .command)
        case .newTab:
            postShortcut(keyCode: 17, modifiers: .command)
        case .closeTab:
            postShortcut(keyCode: 13, modifiers: .command)
        case .nextTab:
            postShortcut(keyCode: 48, modifiers: .control)
        case .previousTab:
            postShortcut(keyCode: 48, modifiers: [.control, .shift])
        case .back:
            postShortcut(keyCode: 33, modifiers: .command)
        case .forward:
            postShortcut(keyCode: 30, modifiers: .command)
        case .reload:
            postShortcut(keyCode: 15, modifiers: .command)
        case .minimize:
            postShortcut(keyCode: 46, modifiers: .command)
        case .fullScreen:
            postShortcut(keyCode: 3, modifiers: [.command, .control])
        case .switchToLastApp:
            postShortcut(keyCode: 48, modifiers: .command)
        case .openApplication(let bundleIdentifier, _):
            if let url = NSWorkspace.shared.urlForApplication(withBundleIdentifier: bundleIdentifier) {
                NSWorkspace.shared.openApplication(at: url, configuration: NSWorkspace.OpenConfiguration())
            }
        case .openFile(let path), .openFolder(let path):
            NSWorkspace.shared.open(URL(fileURLWithPath: path))
        case .openURL(let string):
            if let url = URL(string: string) {
                NSWorkspace.shared.open(url)
            }
        case .keyboardShortcut(let keyCode, let modifiers):
            postShortcut(keyCode: CGKeyCode(keyCode), modifiers: modifiers)
        case .typeText(let text):
            type(text)
        case .runShortcut(let name):
            run("/usr/bin/shortcuts", ["run", name])
        case .runShellCommand(let command):
            run("/bin/zsh", ["-lc", command])
        }
    }

    static func postShortcut(keyCode: CGKeyCode, modifiers: ShortcutModifiers) {
        let flags = cgFlags(from: modifiers)
        let source = CGEventSource(stateID: .hidSystemState)
        let down = CGEvent(keyboardEventSource: source, virtualKey: keyCode, keyDown: true)
        let up = CGEvent(keyboardEventSource: source, virtualKey: keyCode, keyDown: false)
        down?.flags = flags
        up?.flags = flags
        down?.post(tap: .cghidEventTap)
        up?.post(tap: .cghidEventTap)
    }

    private static func cgFlags(from modifiers: ShortcutModifiers) -> CGEventFlags {
        var flags: CGEventFlags = []
        if modifiers.contains(.command) { flags.insert(.maskCommand) }
        if modifiers.contains(.option) { flags.insert(.maskAlternate) }
        if modifiers.contains(.control) { flags.insert(.maskControl) }
        if modifiers.contains(.shift) { flags.insert(.maskShift) }
        if modifiers.contains(.function) { flags.insert(.maskSecondaryFn) }
        return flags
    }

    private static func type(_ text: String) {
        let source = CGEventSource(stateID: .hidSystemState)
        for scalar in text.utf16 {
            var character = scalar
            let down = CGEvent(keyboardEventSource: source, virtualKey: 0, keyDown: true)
            let up = CGEvent(keyboardEventSource: source, virtualKey: 0, keyDown: false)
            down?.keyboardSetUnicodeString(stringLength: 1, unicodeString: &character)
            up?.keyboardSetUnicodeString(stringLength: 1, unicodeString: &character)
            down?.post(tap: .cghidEventTap)
            up?.post(tap: .cghidEventTap)
        }
    }

    private static func run(_ launchPath: String, _ arguments: [String]) {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: launchPath)
        process.arguments = arguments
        try? process.run()
    }
}

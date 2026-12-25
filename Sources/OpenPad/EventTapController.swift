import AppKit
import CoreGraphics
import Foundation
import OpenPadCore

/// Session-level event tap that watches the trigger modifier and, while the pad
/// is active, can freeze the pointer and swallow clicks, drags, and scrolls.
final class EventTapController {
    var onModifierFlags: ((UInt64) -> Void)?
    var onEscape: (() -> Void)?
    var shouldSuppressPointer: () -> Bool = { false }
    var shouldFreezeCursor: () -> Bool = { false }
    var isPadActive: () -> Bool = { false }

    private var tap: CFMachPort?
    private var runLoopSource: CFRunLoopSource?
    private var globalMonitor: Any?
    private var localMonitor: Any?
    private var terminateObserver: NSObjectProtocol?

    var isTapActive: Bool { tap != nil }

    func start() {
        startMonitors()
        startTap()
        observeTermination()
    }

    /// Recreates the event tap after Accessibility is granted post-launch.
    func ensureTapRunning() {
        if tap == nil {
            startTap()
        }
    }

    func stop() {
        CursorFreeze.restore()
        if let tap {
            CGEvent.tapEnable(tap: tap, enable: false)
        }
        if let runLoopSource {
            CFRunLoopRemoveSource(CFRunLoopGetMain(), runLoopSource, .commonModes)
        }
        tap = nil
        runLoopSource = nil
        if let globalMonitor {
            NSEvent.removeMonitor(globalMonitor)
        }
        if let localMonitor {
            NSEvent.removeMonitor(localMonitor)
        }
        globalMonitor = nil
        localMonitor = nil
        if let terminateObserver {
            NotificationCenter.default.removeObserver(terminateObserver)
        }
        terminateObserver = nil
        if EventTapController.shared === self {
            EventTapController.shared = nil
        }
    }

    deinit {
        CursorFreeze.restore()
        stop()
    }

    private func observeTermination() {
        if terminateObserver != nil { return }
        terminateObserver = NotificationCenter.default.addObserver(
            forName: NSApplication.willTerminateNotification,
            object: nil,
            queue: .main
        ) { _ in
            CursorFreeze.restore()
        }
    }

    private func startMonitors() {
        let handler: (NSEvent) -> Void = { [weak self] event in
            self?.onModifierFlags?(UInt64(event.modifierFlags.rawValue))
        }
        globalMonitor = NSEvent.addGlobalMonitorForEvents(matching: .flagsChanged, handler: handler)
        localMonitor = NSEvent.addLocalMonitorForEvents(matching: .flagsChanged) { event in
            handler(event)
            return event
        }
        onModifierFlags?(UInt64(NSEvent.modifierFlags.rawValue))
    }

    private func startTap() {
        if tap != nil { return }
        EventTapController.shared = self
        let mask = EventTapController.makeEventMask()

        let created = makeTap(location: .cghidEventTap, mask: mask)
            ?? makeTap(location: .cgSessionEventTap, mask: mask)
        guard let tap = created else {
            NSLog("OpenPad: CGEventTap unavailable; grant the input permission in System Settings.")
            return
        }
        self.tap = tap
        let source = CFMachPortCreateRunLoopSource(kCFAllocatorDefault, tap, 0)
        runLoopSource = source
        CFRunLoopAddSource(CFRunLoopGetMain(), source, .commonModes)
        CGEvent.tapEnable(tap: tap, enable: true)
    }

    private func makeTap(location: CGEventTapLocation, mask: CGEventMask) -> CFMachPort? {
        CGEvent.tapCreate(
            tap: location,
            place: .headInsertEventTap,
            options: .defaultTap,
            eventsOfInterest: mask,
            callback: EventTapController.callback,
            userInfo: nil
        )
    }

    /// Built from explicit `UInt64` bits so newer Swift compilers do not time out
    /// type-checking a long chain of `CGEventMask` shifts.
    private static func makeEventMask() -> CGEventMask {
        let mouseMoved: UInt64 = UInt64(1) << CGEventType.mouseMoved.rawValue
        let leftMouseDown: UInt64 = UInt64(1) << CGEventType.leftMouseDown.rawValue
        let leftMouseUp: UInt64 = UInt64(1) << CGEventType.leftMouseUp.rawValue
        let rightMouseDown: UInt64 = UInt64(1) << CGEventType.rightMouseDown.rawValue
        let rightMouseUp: UInt64 = UInt64(1) << CGEventType.rightMouseUp.rawValue
        let otherMouseDown: UInt64 = UInt64(1) << CGEventType.otherMouseDown.rawValue
        let otherMouseUp: UInt64 = UInt64(1) << CGEventType.otherMouseUp.rawValue
        let leftMouseDragged: UInt64 = UInt64(1) << CGEventType.leftMouseDragged.rawValue
        let rightMouseDragged: UInt64 = UInt64(1) << CGEventType.rightMouseDragged.rawValue
        let otherMouseDragged: UInt64 = UInt64(1) << CGEventType.otherMouseDragged.rawValue
        let scrollWheel: UInt64 = UInt64(1) << CGEventType.scrollWheel.rawValue
        let flagsChanged: UInt64 = UInt64(1) << CGEventType.flagsChanged.rawValue
        let keyDown: UInt64 = UInt64(1) << CGEventType.keyDown.rawValue
        let tapDisabledByTimeout: UInt64 = UInt64(1) << CGEventType.tapDisabledByTimeout.rawValue
        let tapDisabledByUserInput: UInt64 = UInt64(1) << CGEventType.tapDisabledByUserInput.rawValue
        let mask = mouseMoved
            | leftMouseDown
            | leftMouseUp
            | rightMouseDown
            | rightMouseUp
            | otherMouseDown
            | otherMouseUp
            | leftMouseDragged
            | rightMouseDragged
            | otherMouseDragged
            | scrollWheel
            | flagsChanged
            | keyDown
            | tapDisabledByTimeout
            | tapDisabledByUserInput
        return CGEventMask(mask)
    }

    private static weak var shared: EventTapController?

    private static let callback: CGEventTapCallBack = { _, type, event, _ in
        guard let controller = EventTapController.shared else {
            CursorFreeze.restore()
            return Unmanaged.passUnretained(event)
        }
        if type == .tapDisabledByTimeout || type == .tapDisabledByUserInput {
            CursorFreeze.restore()
            if let tap = controller.tap {
                CGEvent.tapEnable(tap: tap, enable: true)
            }
            if controller.shouldFreezeCursor() {
                CursorFreeze.freeze()
            }
            return Unmanaged.passUnretained(event)
        }
        if type == .flagsChanged {
            controller.onModifierFlags?(event.flags.rawValue)
            return Unmanaged.passUnretained(event)
        }
        if type == .keyDown {
            let keyCode = event.getIntegerValueField(.keyboardEventKeycode)
            if keyCode == 53, controller.isPadActive() {
                DispatchQueue.main.async {
                    controller.onEscape?()
                }
                return nil
            }
            return Unmanaged.passUnretained(event)
        }
        let freeze = controller.shouldFreezeCursor()
        let suppress = freeze || controller.shouldSuppressPointer()
        if suppress, EventTapController.isPointerEvent(type) {
            if freeze {
                CursorFreeze.pin()
                return nil
            }
            switch type {
            case .mouseMoved, .leftMouseDown, .leftMouseUp, .leftMouseDragged, .rightMouseDown, .rightMouseUp:
                return nil
            default:
                break
            }
        }
        return Unmanaged.passUnretained(event)
    }

    private static func isPointerEvent(_ type: CGEventType) -> Bool {
        switch type {
        case .mouseMoved,
             .leftMouseDown,
             .leftMouseUp,
             .rightMouseDown,
             .rightMouseUp,
             .otherMouseDown,
             .otherMouseUp,
             .leftMouseDragged,
             .rightMouseDragged,
             .otherMouseDragged,
             .scrollWheel:
            return true
        default:
            return false
        }
    }
}

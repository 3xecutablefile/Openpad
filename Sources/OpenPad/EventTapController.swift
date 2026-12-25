import AppKit
import CoreGraphics
import Foundation
import OpenPadCore

/// Session-level event tap that watches the trigger modifier and, while a
/// single finger owns an enabled zone, swallows pointer motion and clicks.
final class EventTapController {
    var onModifierFlags: ((UInt64) -> Void)?
    var shouldSuppressPointer: () -> Bool = { false }

    private var tap: CFMachPort?
    private var runLoopSource: CFRunLoopSource?
    private var globalMonitor: Any?
    private var localMonitor: Any?

    func start() {
        startMonitors()
        startTap()
    }

    func stop() {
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
        EventTapController.shared = self
        let eventTypes: [CGEventType] = [
            .mouseMoved,
            .leftMouseDown,
            .leftMouseUp,
            .leftMouseDragged,
            .rightMouseDown,
            .rightMouseUp,
            .flagsChanged,
            .tapDisabledByTimeout,
            .tapDisabledByUserInput,
        ]
        let mask: CGEventMask = eventTypes.reduce(0) { partial, type in
            partial | (CGEventMask(1) << type.rawValue)
        }

        guard let tap = CGEvent.tapCreate(
            tap: .cgSessionEventTap,
            place: .headInsertEventTap,
            options: .defaultTap,
            eventsOfInterest: mask,
            callback: EventTapController.callback,
            userInfo: nil
        ) else {
            NSLog("OpenPad: CGEventTap unavailable; grant the input permission in System Settings.")
            return
        }
        self.tap = tap
        let source = CFMachPortCreateRunLoopSource(kCFAllocatorDefault, tap, 0)
        runLoopSource = source
        CFRunLoopAddSource(CFRunLoopGetMain(), source, .commonModes)
        CGEvent.tapEnable(tap: tap, enable: true)
    }

    private static weak var shared: EventTapController?

    private static let callback: CGEventTapCallBack = { _, type, event, _ in
        guard let controller = EventTapController.shared else {
            return Unmanaged.passUnretained(event)
        }
        if type == .tapDisabledByTimeout || type == .tapDisabledByUserInput {
            if let tap = controller.tap {
                CGEvent.tapEnable(tap: tap, enable: true)
            }
            return Unmanaged.passUnretained(event)
        }
        if type == .flagsChanged {
            controller.onModifierFlags?(event.flags.rawValue)
            return Unmanaged.passUnretained(event)
        }
        if controller.shouldSuppressPointer() {
            switch type {
            case .mouseMoved, .leftMouseDown, .leftMouseUp, .leftMouseDragged, .rightMouseDown, .rightMouseUp:
                return nil
            default:
                break
            }
        }
        return Unmanaged.passUnretained(event)
    }
}

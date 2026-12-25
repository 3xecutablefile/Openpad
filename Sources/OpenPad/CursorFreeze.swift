import CoreGraphics
import Foundation

/// Dissociates the hardware mouse from the on-screen cursor so the pointer
/// stays put while OpenPad owns the trackpad. Every exit path must call `restore()`.
enum CursorFreeze {
    private static let lock = NSLock()
    private static var frozen = false
    private static var savedLocation: CGPoint?

    static var isFrozen: Bool {
        lock.lock()
        defer { lock.unlock() }
        return frozen
    }

    static func freeze() {
        lock.lock()
        defer { lock.unlock() }
        if frozen {
            CGAssociateMouseAndMouseCursorPosition(0)
            return
        }
        savedLocation = CGEvent(source: nil)?.location
        CGAssociateMouseAndMouseCursorPosition(0)
        frozen = true
        if let savedLocation {
            CGWarpMouseCursorPosition(savedLocation)
        }
    }

    static func restore() {
        lock.lock()
        defer { lock.unlock() }
        CGAssociateMouseAndMouseCursorPosition(1)
        if frozen, let savedLocation {
            CGWarpMouseCursorPosition(savedLocation)
        }
        savedLocation = nil
        frozen = false
    }
}

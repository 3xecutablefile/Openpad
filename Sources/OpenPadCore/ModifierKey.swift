import Foundation

/// Hardware modifier used to activate the control pad.
public enum ModifierKey: String, Codable, CaseIterable, Sendable, Identifiable {
    case rightOption
    case leftOption
    case rightCommand
    case leftCommand
    case rightControl
    case leftControl
    case control
    case fn
    case rightShift
    case leftShift

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .rightOption: return "Right Option"
        case .leftOption: return "Left Option"
        case .rightCommand: return "Right Command"
        case .leftCommand: return "Left Command"
        case .rightControl: return "Right Control"
        case .leftControl: return "Left Control"
        case .control: return "Control (either)"
        case .fn: return "Fn / Globe"
        case .rightShift: return "Right Shift"
        case .leftShift: return "Left Shift"
        }
    }

    /// Device-dependent CGEvent flag bits (`NX_DEVICE*` masks).
    public var deviceFlagMask: UInt64 {
        switch self {
        case .leftControl: return 0x0000_0001
        case .leftShift: return 0x0000_0002
        case .rightShift: return 0x0000_0004
        case .leftCommand: return 0x0000_0008
        case .rightCommand: return 0x0000_0010
        case .leftOption: return 0x0000_0020
        case .rightOption: return 0x0000_0040
        case .rightControl: return 0x0000_2000
        case .control: return 0x0000_0001 | 0x0000_2000
        case .fn: return 0x0080_0000
        }
    }

    /// Generic CGEvent / NSEvent modifier masks, used when device bits are absent.
    public var genericFlagMask: UInt64 {
        switch self {
        case .leftControl, .rightControl, .control: return 0x0004_0000
        case .leftShift, .rightShift: return 0x0002_0000
        case .leftCommand, .rightCommand: return 0x0010_0000
        case .leftOption, .rightOption: return 0x0008_0000
        case .fn: return 0x0080_0000
        }
    }

    public func isHeld(in flags: UInt64) -> Bool {
        if (flags & deviceFlagMask) != 0 {
            return true
        }
        // Fall back to the generic mask only for keys that are unique, or when
        // the caller asked for either Control. Left/right pairs need device bits.
        switch self {
        case .control, .fn:
            return (flags & genericFlagMask) != 0
        default:
            return false
        }
    }
}

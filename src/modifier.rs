use serde::{Deserialize, Serialize};

/// Hardware modifier used to activate the control pad.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ModifierKey {
    #[default]
    RightOption,
    LeftOption,
    RightCommand,
    LeftCommand,
    RightControl,
    LeftControl,
    Control,
    Fn,
    RightShift,
    LeftShift,
}

impl ModifierKey {
    pub const ALL: [ModifierKey; 10] = [
        Self::RightOption,
        Self::LeftOption,
        Self::RightCommand,
        Self::LeftCommand,
        Self::RightControl,
        Self::LeftControl,
        Self::Control,
        Self::Fn,
        Self::RightShift,
        Self::LeftShift,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::RightOption => "Right Option",
            Self::LeftOption => "Left Option",
            Self::RightCommand => "Right Command",
            Self::LeftCommand => "Left Command",
            Self::RightControl => "Right Control",
            Self::LeftControl => "Left Control",
            Self::Control => "Control (either)",
            Self::Fn => "Fn / Globe",
            Self::RightShift => "Right Shift",
            Self::LeftShift => "Left Shift",
        }
    }

    /// Device-dependent CGEvent flag bits (`NX_DEVICE*` masks).
    pub fn device_flag_mask(self) -> u64 {
        match self {
            Self::LeftControl => 0x0000_0001,
            Self::LeftShift => 0x0000_0002,
            Self::RightShift => 0x0000_0004,
            Self::LeftCommand => 0x0000_0008,
            Self::RightCommand => 0x0000_0010,
            Self::LeftOption => 0x0000_0020,
            Self::RightOption => 0x0000_0040,
            Self::RightControl => 0x0000_2000,
            Self::Control => 0x0000_0001 | 0x0000_2000,
            Self::Fn => 0x0080_0000,
        }
    }

    /// Generic CGEvent / NSEvent modifier masks, used when device bits are absent.
    pub fn generic_flag_mask(self) -> u64 {
        match self {
            Self::LeftControl | Self::RightControl | Self::Control => 0x0004_0000,
            Self::LeftShift | Self::RightShift => 0x0002_0000,
            Self::LeftCommand | Self::RightCommand => 0x0010_0000,
            Self::LeftOption | Self::RightOption => 0x0008_0000,
            Self::Fn => 0x0080_0000,
        }
    }

    pub fn is_held(self, flags: u64) -> bool {
        if (flags & self.device_flag_mask()) != 0 {
            return true;
        }
        match self {
            Self::Control | Self::Fn => (flags & self.generic_flag_mask()) != 0,
            _ => false,
        }
    }
}

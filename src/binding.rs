use serde::de::{self, Deserializer, MapAccess, Visitor};
use serde::ser::{SerializeMap, Serializer};
use serde::{Deserialize, Serialize};
use std::fmt;

use crate::action::{PadAction, ShortcutModifiers};

#[derive(Clone, Debug, PartialEq)]
pub enum SliderBinding {
    None,
    Volume,
    DisplayBrightness,
    KeyboardBrightness,
    Scroll,
    Zoom,
    SwitchApps,
    SwitchTabs,
    SwitchDesktops,
    UndoRedo,
    MediaScrub,
    Custom { up: PadAction, down: PadAction },
}

impl Default for SliderBinding {
    fn default() -> Self {
        Self::None
    }
}

impl SliderBinding {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::None => "Off",
            Self::Volume => "Volume",
            Self::DisplayBrightness => "Display Brightness",
            Self::KeyboardBrightness => "Keyboard Brightness",
            Self::Scroll => "Scroll",
            Self::Zoom => "Zoom",
            Self::SwitchApps => "Switch Apps",
            Self::SwitchTabs => "Switch Tabs",
            Self::SwitchDesktops => "Switch Desktops",
            Self::UndoRedo => "Undo/Redo",
            Self::MediaScrub => "Media Scrub",
            Self::Custom { .. } => "Custom Up/Down",
        }
    }

    pub fn is_continuous_level(&self) -> bool {
        matches!(
            self,
            Self::Volume | Self::DisplayBrightness | Self::KeyboardBrightness
        )
    }

    pub fn action_for(&self, step: i32) -> PadAction {
        if step == 0 {
            return PadAction::None;
        }
        let going_up = step > 0;
        match self {
            Self::None => PadAction::None,
            Self::Volume => {
                if going_up {
                    PadAction::VolumeUp
                } else {
                    PadAction::VolumeDown
                }
            }
            Self::DisplayBrightness => {
                if going_up {
                    PadAction::BrightnessUp
                } else {
                    PadAction::BrightnessDown
                }
            }
            Self::KeyboardBrightness => {
                if going_up {
                    PadAction::KeyboardBrightnessUp
                } else {
                    PadAction::KeyboardBrightnessDown
                }
            }
            Self::Scroll => PadAction::KeyboardShortcut {
                key_code: if going_up { 126 } else { 125 },
                modifiers: ShortcutModifiers::empty(),
            },
            Self::Zoom => PadAction::KeyboardShortcut {
                key_code: if going_up { 24 } else { 27 },
                modifiers: ShortcutModifiers::COMMAND,
            },
            Self::SwitchApps => PadAction::KeyboardShortcut {
                key_code: 48,
                modifiers: if going_up {
                    ShortcutModifiers::COMMAND
                } else {
                    ShortcutModifiers::COMMAND.union(ShortcutModifiers::SHIFT)
                },
            },
            Self::SwitchTabs => {
                if going_up {
                    PadAction::NextTab
                } else {
                    PadAction::PreviousTab
                }
            }
            Self::SwitchDesktops => PadAction::KeyboardShortcut {
                key_code: if going_up { 124 } else { 123 },
                modifiers: ShortcutModifiers::CONTROL,
            },
            Self::UndoRedo => {
                if going_up {
                    PadAction::Redo
                } else {
                    PadAction::Undo
                }
            }
            Self::MediaScrub => PadAction::KeyboardShortcut {
                key_code: if going_up { 124 } else { 123 },
                modifiers: ShortcutModifiers::empty(),
            },
            Self::Custom { up, down } => {
                if going_up {
                    up.clone()
                } else {
                    down.clone()
                }
            }
        }
    }
}

#[derive(Serialize)]
struct Empty {}

#[derive(Serialize, Deserialize)]
struct CustomPayload {
    up: PadAction,
    down: PadAction,
}

impl Serialize for SliderBinding {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(1))?;
        match self {
            Self::None => map.serialize_entry("none", &Empty {})?,
            Self::Volume => map.serialize_entry("volume", &Empty {})?,
            Self::DisplayBrightness => map.serialize_entry("displayBrightness", &Empty {})?,
            Self::KeyboardBrightness => map.serialize_entry("keyboardBrightness", &Empty {})?,
            Self::Scroll => map.serialize_entry("scroll", &Empty {})?,
            Self::Zoom => map.serialize_entry("zoom", &Empty {})?,
            Self::SwitchApps => map.serialize_entry("switchApps", &Empty {})?,
            Self::SwitchTabs => map.serialize_entry("switchTabs", &Empty {})?,
            Self::SwitchDesktops => map.serialize_entry("switchDesktops", &Empty {})?,
            Self::UndoRedo => map.serialize_entry("undoRedo", &Empty {})?,
            Self::MediaScrub => map.serialize_entry("mediaScrub", &Empty {})?,
            Self::Custom { up, down } => map.serialize_entry(
                "custom",
                &CustomPayload {
                    up: up.clone(),
                    down: down.clone(),
                },
            )?,
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for SliderBinding {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct BindingVisitor;
        impl<'de> Visitor<'de> for BindingVisitor {
            type Value = SliderBinding;
            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a Swift-compatible SliderBinding object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let Some(key) = map.next_key::<String>()? else {
                    return Err(de::Error::custom("empty SliderBinding"));
                };
                Ok(match key.as_str() {
                    "none" => {
                        let _: serde_json::Value = map.next_value()?;
                        SliderBinding::None
                    }
                    "volume" => {
                        let _: serde_json::Value = map.next_value()?;
                        SliderBinding::Volume
                    }
                    "displayBrightness" => {
                        let _: serde_json::Value = map.next_value()?;
                        SliderBinding::DisplayBrightness
                    }
                    "keyboardBrightness" => {
                        let _: serde_json::Value = map.next_value()?;
                        SliderBinding::KeyboardBrightness
                    }
                    "scroll" => {
                        let _: serde_json::Value = map.next_value()?;
                        SliderBinding::Scroll
                    }
                    "zoom" => {
                        let _: serde_json::Value = map.next_value()?;
                        SliderBinding::Zoom
                    }
                    "switchApps" => {
                        let _: serde_json::Value = map.next_value()?;
                        SliderBinding::SwitchApps
                    }
                    "switchTabs" => {
                        let _: serde_json::Value = map.next_value()?;
                        SliderBinding::SwitchTabs
                    }
                    "switchDesktops" => {
                        let _: serde_json::Value = map.next_value()?;
                        SliderBinding::SwitchDesktops
                    }
                    "undoRedo" => {
                        let _: serde_json::Value = map.next_value()?;
                        SliderBinding::UndoRedo
                    }
                    "mediaScrub" => {
                        let _: serde_json::Value = map.next_value()?;
                        SliderBinding::MediaScrub
                    }
                    "custom" => {
                        let payload: CustomPayload = map.next_value()?;
                        SliderBinding::Custom {
                            up: payload.up,
                            down: payload.down,
                        }
                    }
                    other => return Err(de::Error::unknown_variant(other, &["volume"])),
                })
            }
        }
        deserializer.deserialize_map(BindingVisitor)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SliderEdge {
    Left,
    Right,
    Bottom,
}

impl SliderEdge {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Left => "Left Edge",
            Self::Right => "Right Edge",
            Self::Bottom => "Bottom Edge",
        }
    }

    pub fn is_vertical(self) -> bool {
        self != Self::Bottom
    }
}

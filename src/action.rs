use serde::de::{self, Deserializer, MapAccess, Visitor};
use serde::ser::{SerializeMap, Serializer};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ShortcutModifiers {
    pub raw_value: u64,
}

impl ShortcutModifiers {
    pub const COMMAND: Self = Self { raw_value: 1 << 0 };
    pub const OPTION: Self = Self { raw_value: 1 << 1 };
    pub const CONTROL: Self = Self { raw_value: 1 << 2 };
    pub const SHIFT: Self = Self { raw_value: 1 << 3 };
    pub const FUNCTION: Self = Self { raw_value: 1 << 4 };

    pub fn empty() -> Self {
        Self { raw_value: 0 }
    }

    pub fn contains(self, other: Self) -> bool {
        self.raw_value & other.raw_value == other.raw_value
    }

    pub fn union(self, other: Self) -> Self {
        Self {
            raw_value: self.raw_value | other.raw_value,
        }
    }

    pub fn display_name(self) -> String {
        let mut parts = String::new();
        if self.contains(Self::CONTROL) {
            parts.push('⌃');
        }
        if self.contains(Self::OPTION) {
            parts.push('⌥');
        }
        if self.contains(Self::SHIFT) {
            parts.push('⇧');
        }
        if self.contains(Self::COMMAND) {
            parts.push('⌘');
        }
        if self.contains(Self::FUNCTION) {
            parts.push_str("fn");
        }
        parts
    }
}

impl std::ops::BitOr for ShortcutModifiers {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        self.union(rhs)
    }
}

/// Every action OpenPad can fire from a button, slider step, or recognized shape.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum PadAction {
    #[default]
    None,
    PlayPause,
    NextTrack,
    PreviousTrack,
    VolumeUp,
    VolumeDown,
    VolumeSet(f64),
    Mute,
    BrightnessUp,
    BrightnessDown,
    BrightnessSet(f64),
    KeyboardBrightnessUp,
    KeyboardBrightnessDown,
    SleepDisplay,
    LockScreen,
    Screenshot,
    MissionControl,
    AppWindows,
    ShowDesktop,
    Spotlight,
    Copy,
    Paste,
    Cut,
    Undo,
    Redo,
    SelectAll,
    NewTab,
    CloseTab,
    NextTab,
    PreviousTab,
    Back,
    Forward,
    Reload,
    Minimize,
    FullScreen,
    SwitchToLastApp,
    OpenApplication {
        bundle_identifier: String,
        name: String,
    },
    OpenFile(String),
    OpenFolder(String),
    OpenURL(String),
    KeyboardShortcut {
        key_code: u16,
        modifiers: ShortcutModifiers,
    },
    Scroll {
        dx: f64,
        dy: f64,
    },
    TypeText(String),
    RunShortcut(String),
    RunShellCommand(String),
}

impl PadAction {
    pub fn display_name(&self) -> String {
        match self {
            Self::None => "None".into(),
            Self::PlayPause => "Play/Pause".into(),
            Self::NextTrack => "Next Track".into(),
            Self::PreviousTrack => "Previous Track".into(),
            Self::VolumeUp => "Volume Up".into(),
            Self::VolumeDown => "Volume Down".into(),
            Self::VolumeSet(value) => format!("Volume {}%", (value * 100.0).round() as i32),
            Self::Mute => "Mute".into(),
            Self::BrightnessUp => "Brightness Up".into(),
            Self::BrightnessDown => "Brightness Down".into(),
            Self::BrightnessSet(value) => format!("Brightness {}%", (value * 100.0).round() as i32),
            Self::KeyboardBrightnessUp => "Keyboard Brightness Up".into(),
            Self::KeyboardBrightnessDown => "Keyboard Brightness Down".into(),
            Self::SleepDisplay => "Sleep Display".into(),
            Self::LockScreen => "Lock Screen".into(),
            Self::Screenshot => "Screenshot".into(),
            Self::MissionControl => "Mission Control".into(),
            Self::AppWindows => "App Windows".into(),
            Self::ShowDesktop => "Show Desktop".into(),
            Self::Spotlight => "Spotlight".into(),
            Self::Copy => "Copy".into(),
            Self::Paste => "Paste".into(),
            Self::Cut => "Cut".into(),
            Self::Undo => "Undo".into(),
            Self::Redo => "Redo".into(),
            Self::SelectAll => "Select All".into(),
            Self::NewTab => "New Tab".into(),
            Self::CloseTab => "Close Tab".into(),
            Self::NextTab => "Next Tab".into(),
            Self::PreviousTab => "Previous Tab".into(),
            Self::Back => "Back".into(),
            Self::Forward => "Forward".into(),
            Self::Reload => "Reload".into(),
            Self::Minimize => "Minimize".into(),
            Self::FullScreen => "Full Screen".into(),
            Self::SwitchToLastApp => "Switch to Last App".into(),
            Self::OpenApplication { name, .. } => format!("Open {name}"),
            Self::OpenFile(path) => format!("Open File {}", file_name(path)),
            Self::OpenFolder(path) => format!("Open Folder {}", file_name(path)),
            Self::OpenURL(url) => format!("Open {url}"),
            Self::KeyboardShortcut {
                key_code,
                modifiers,
            } => {
                format!(
                    "Shortcut {}",
                    crate::gui_support::ShortcutFormatting::display(*key_code, *modifiers)
                )
            }
            Self::Scroll { .. } => "Scroll".into(),
            Self::TypeText(text) => {
                let clipped = if text.chars().count() > 24 {
                    format!("{}…", text.chars().take(24).collect::<String>())
                } else {
                    text.clone()
                };
                format!("Type “{clipped}”")
            }
            Self::RunShortcut(name) => format!("Shortcut: {name}"),
            Self::RunShellCommand(command) => {
                let clipped = if command.chars().count() > 28 {
                    format!("{}…", command.chars().take(28).collect::<String>())
                } else {
                    command.clone()
                };
                format!("Run {clipped}")
            }
        }
    }

    pub fn requires_accessibility(&self) -> bool {
        !matches!(
            self,
            Self::None
                | Self::PlayPause
                | Self::NextTrack
                | Self::PreviousTrack
                | Self::VolumeUp
                | Self::VolumeDown
                | Self::VolumeSet(_)
                | Self::Mute
                | Self::BrightnessUp
                | Self::BrightnessDown
                | Self::BrightnessSet(_)
                | Self::KeyboardBrightnessUp
                | Self::KeyboardBrightnessDown
                | Self::SleepDisplay
                | Self::MissionControl
                | Self::AppWindows
                | Self::ShowDesktop
                | Self::Spotlight
                | Self::OpenApplication { .. }
                | Self::OpenFile(_)
                | Self::OpenFolder(_)
                | Self::OpenURL(_)
                | Self::RunShortcut(_)
                | Self::RunShellCommand(_)
        )
    }

    pub fn shortcut_display_name(&self) -> String {
        if let Self::KeyboardShortcut {
            key_code,
            modifiers,
        } = self
        {
            crate::gui_support::ShortcutFormatting::display(*key_code, *modifiers)
        } else {
            self.display_name()
        }
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

#[derive(Serialize)]
struct Empty {}

#[derive(Serialize, Deserialize)]
struct Underscore0<T> {
    #[serde(rename = "_0")]
    value: T,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OpenApplicationPayload {
    bundle_identifier: String,
    name: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct KeyboardShortcutPayload {
    key_code: u16,
    modifiers: ShortcutModifiers,
}

#[derive(Serialize, Deserialize)]
struct ScrollPayload {
    dx: f64,
    dy: f64,
}

impl Serialize for PadAction {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(1))?;
        match self {
            Self::None => map.serialize_entry("none", &Empty {})?,
            Self::PlayPause => map.serialize_entry("playPause", &Empty {})?,
            Self::NextTrack => map.serialize_entry("nextTrack", &Empty {})?,
            Self::PreviousTrack => map.serialize_entry("previousTrack", &Empty {})?,
            Self::VolumeUp => map.serialize_entry("volumeUp", &Empty {})?,
            Self::VolumeDown => map.serialize_entry("volumeDown", &Empty {})?,
            Self::VolumeSet(value) => map.serialize_entry("volumeSet", &Underscore0 { value })?,
            Self::Mute => map.serialize_entry("mute", &Empty {})?,
            Self::BrightnessUp => map.serialize_entry("brightnessUp", &Empty {})?,
            Self::BrightnessDown => map.serialize_entry("brightnessDown", &Empty {})?,
            Self::BrightnessSet(value) => {
                map.serialize_entry("brightnessSet", &Underscore0 { value })?
            }
            Self::KeyboardBrightnessUp => map.serialize_entry("keyboardBrightnessUp", &Empty {})?,
            Self::KeyboardBrightnessDown => {
                map.serialize_entry("keyboardBrightnessDown", &Empty {})?
            }
            Self::SleepDisplay => map.serialize_entry("sleepDisplay", &Empty {})?,
            Self::LockScreen => map.serialize_entry("lockScreen", &Empty {})?,
            Self::Screenshot => map.serialize_entry("screenshot", &Empty {})?,
            Self::MissionControl => map.serialize_entry("missionControl", &Empty {})?,
            Self::AppWindows => map.serialize_entry("appWindows", &Empty {})?,
            Self::ShowDesktop => map.serialize_entry("showDesktop", &Empty {})?,
            Self::Spotlight => map.serialize_entry("spotlight", &Empty {})?,
            Self::Copy => map.serialize_entry("copy", &Empty {})?,
            Self::Paste => map.serialize_entry("paste", &Empty {})?,
            Self::Cut => map.serialize_entry("cut", &Empty {})?,
            Self::Undo => map.serialize_entry("undo", &Empty {})?,
            Self::Redo => map.serialize_entry("redo", &Empty {})?,
            Self::SelectAll => map.serialize_entry("selectAll", &Empty {})?,
            Self::NewTab => map.serialize_entry("newTab", &Empty {})?,
            Self::CloseTab => map.serialize_entry("closeTab", &Empty {})?,
            Self::NextTab => map.serialize_entry("nextTab", &Empty {})?,
            Self::PreviousTab => map.serialize_entry("previousTab", &Empty {})?,
            Self::Back => map.serialize_entry("back", &Empty {})?,
            Self::Forward => map.serialize_entry("forward", &Empty {})?,
            Self::Reload => map.serialize_entry("reload", &Empty {})?,
            Self::Minimize => map.serialize_entry("minimize", &Empty {})?,
            Self::FullScreen => map.serialize_entry("fullScreen", &Empty {})?,
            Self::SwitchToLastApp => map.serialize_entry("switchToLastApp", &Empty {})?,
            Self::OpenApplication {
                bundle_identifier,
                name,
            } => map.serialize_entry(
                "openApplication",
                &OpenApplicationPayload {
                    bundle_identifier: bundle_identifier.clone(),
                    name: name.clone(),
                },
            )?,
            Self::OpenFile(path) => {
                map.serialize_entry("openFile", &Underscore0 { value: path })?
            }
            Self::OpenFolder(path) => {
                map.serialize_entry("openFolder", &Underscore0 { value: path })?
            }
            Self::OpenURL(url) => map.serialize_entry("openURL", &Underscore0 { value: url })?,
            Self::KeyboardShortcut {
                key_code,
                modifiers,
            } => map.serialize_entry(
                "keyboardShortcut",
                &KeyboardShortcutPayload {
                    key_code: *key_code,
                    modifiers: *modifiers,
                },
            )?,
            Self::TypeText(text) => {
                map.serialize_entry("typeText", &Underscore0 { value: text })?
            }
            Self::RunShortcut(name) => {
                map.serialize_entry("runShortcut", &Underscore0 { value: name })?
            }
            Self::RunShellCommand(command) => {
                map.serialize_entry("runShellCommand", &Underscore0 { value: command })?
            }
            Self::Scroll { dx, dy } => {
                map.serialize_entry("scroll", &ScrollPayload { dx: *dx, dy: *dy })?
            }
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for PadAction {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct PadActionVisitor;
        impl<'de> Visitor<'de> for PadActionVisitor {
            type Value = PadAction;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a Swift-compatible PadAction object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let Some(key) = map.next_key::<String>()? else {
                    return Err(de::Error::custom("empty PadAction"));
                };
                let action = match key.as_str() {
                    "none" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::None
                    }
                    "playPause" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::PlayPause
                    }
                    "nextTrack" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::NextTrack
                    }
                    "previousTrack" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::PreviousTrack
                    }
                    "volumeUp" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::VolumeUp
                    }
                    "volumeDown" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::VolumeDown
                    }
                    "volumeSet" => {
                        PadAction::VolumeSet(map.next_value::<Underscore0<f64>>()?.value)
                    }
                    "mute" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::Mute
                    }
                    "brightnessUp" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::BrightnessUp
                    }
                    "brightnessDown" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::BrightnessDown
                    }
                    "brightnessSet" => {
                        PadAction::BrightnessSet(map.next_value::<Underscore0<f64>>()?.value)
                    }
                    "keyboardBrightnessUp" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::KeyboardBrightnessUp
                    }
                    "keyboardBrightnessDown" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::KeyboardBrightnessDown
                    }
                    "sleepDisplay" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::SleepDisplay
                    }
                    "lockScreen" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::LockScreen
                    }
                    "screenshot" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::Screenshot
                    }
                    "missionControl" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::MissionControl
                    }
                    "appWindows" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::AppWindows
                    }
                    "showDesktop" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::ShowDesktop
                    }
                    "spotlight" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::Spotlight
                    }
                    "copy" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::Copy
                    }
                    "paste" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::Paste
                    }
                    "cut" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::Cut
                    }
                    "undo" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::Undo
                    }
                    "redo" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::Redo
                    }
                    "selectAll" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::SelectAll
                    }
                    "newTab" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::NewTab
                    }
                    "closeTab" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::CloseTab
                    }
                    "nextTab" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::NextTab
                    }
                    "previousTab" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::PreviousTab
                    }
                    "back" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::Back
                    }
                    "forward" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::Forward
                    }
                    "reload" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::Reload
                    }
                    "minimize" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::Minimize
                    }
                    "fullScreen" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::FullScreen
                    }
                    "switchToLastApp" => {
                        let _: serde_json::Value = map.next_value()?;
                        PadAction::SwitchToLastApp
                    }
                    "openApplication" => {
                        let payload: OpenApplicationPayload = map.next_value()?;
                        PadAction::OpenApplication {
                            bundle_identifier: payload.bundle_identifier,
                            name: payload.name,
                        }
                    }
                    "openFile" => {
                        PadAction::OpenFile(map.next_value::<Underscore0<String>>()?.value)
                    }
                    "openFolder" => {
                        PadAction::OpenFolder(map.next_value::<Underscore0<String>>()?.value)
                    }
                    "openURL" => PadAction::OpenURL(map.next_value::<Underscore0<String>>()?.value),
                    "keyboardShortcut" => {
                        let payload: KeyboardShortcutPayload = map.next_value()?;
                        PadAction::KeyboardShortcut {
                            key_code: payload.key_code,
                            modifiers: payload.modifiers,
                        }
                    }
                    "typeText" => {
                        PadAction::TypeText(map.next_value::<Underscore0<String>>()?.value)
                    }
                    "runShortcut" => {
                        PadAction::RunShortcut(map.next_value::<Underscore0<String>>()?.value)
                    }
                    "runShellCommand" => {
                        PadAction::RunShellCommand(map.next_value::<Underscore0<String>>()?.value)
                    }
                    "scroll" => {
                        let payload: ScrollPayload = map.next_value()?;
                        PadAction::Scroll {
                            dx: payload.dx,
                            dy: payload.dy,
                        }
                    }
                    other => return Err(de::Error::unknown_variant(other, &["playPause"])),
                };
                Ok(action)
            }
        }
        deserializer.deserialize_map(PadActionVisitor)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionCategory {
    Media,
    Screen,
    System,
    Editing,
    Tabs,
    Open,
    Custom,
}

impl ActionCategory {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Media => "Media & Sound",
            Self::Screen => "Screen",
            Self::System => "macOS System",
            Self::Editing => "Editing",
            Self::Tabs => "Tabs & Windows",
            Self::Open => "Open",
            Self::Custom => "Custom",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ActionCatalogItem {
    pub id: &'static str,
    pub category: ActionCategory,
    pub title: &'static str,
    pub action: PadAction,
}

pub struct ActionCatalog;

impl ActionCatalog {
    pub fn items() -> Vec<ActionCatalogItem> {
        vec![
            item(
                "playPause",
                ActionCategory::Media,
                "Play/Pause",
                PadAction::PlayPause,
            ),
            item(
                "nextTrack",
                ActionCategory::Media,
                "Next Track",
                PadAction::NextTrack,
            ),
            item(
                "previousTrack",
                ActionCategory::Media,
                "Previous Track",
                PadAction::PreviousTrack,
            ),
            item(
                "volumeUp",
                ActionCategory::Media,
                "Volume Up",
                PadAction::VolumeUp,
            ),
            item(
                "volumeDown",
                ActionCategory::Media,
                "Volume Down",
                PadAction::VolumeDown,
            ),
            item("mute", ActionCategory::Media, "Mute", PadAction::Mute),
            item(
                "brightnessUp",
                ActionCategory::Screen,
                "Brightness Up",
                PadAction::BrightnessUp,
            ),
            item(
                "brightnessDown",
                ActionCategory::Screen,
                "Brightness Down",
                PadAction::BrightnessDown,
            ),
            item(
                "keyboardBrightnessUp",
                ActionCategory::Screen,
                "Keyboard Brightness Up",
                PadAction::KeyboardBrightnessUp,
            ),
            item(
                "keyboardBrightnessDown",
                ActionCategory::Screen,
                "Keyboard Brightness Down",
                PadAction::KeyboardBrightnessDown,
            ),
            item(
                "sleepDisplay",
                ActionCategory::Screen,
                "Sleep Display",
                PadAction::SleepDisplay,
            ),
            item(
                "lockScreen",
                ActionCategory::Screen,
                "Lock Screen",
                PadAction::LockScreen,
            ),
            item(
                "screenshot",
                ActionCategory::Screen,
                "Screenshot",
                PadAction::Screenshot,
            ),
            item(
                "missionControl",
                ActionCategory::System,
                "Mission Control",
                PadAction::MissionControl,
            ),
            item(
                "appWindows",
                ActionCategory::System,
                "App Windows",
                PadAction::AppWindows,
            ),
            item(
                "showDesktop",
                ActionCategory::System,
                "Show Desktop",
                PadAction::ShowDesktop,
            ),
            item(
                "spotlight",
                ActionCategory::System,
                "Spotlight",
                PadAction::Spotlight,
            ),
            item("copy", ActionCategory::Editing, "Copy", PadAction::Copy),
            item("paste", ActionCategory::Editing, "Paste", PadAction::Paste),
            item("cut", ActionCategory::Editing, "Cut", PadAction::Cut),
            item("undo", ActionCategory::Editing, "Undo", PadAction::Undo),
            item("redo", ActionCategory::Editing, "Redo", PadAction::Redo),
            item(
                "selectAll",
                ActionCategory::Editing,
                "Select All",
                PadAction::SelectAll,
            ),
            item("newTab", ActionCategory::Tabs, "New Tab", PadAction::NewTab),
            item(
                "closeTab",
                ActionCategory::Tabs,
                "Close Tab",
                PadAction::CloseTab,
            ),
            item(
                "nextTab",
                ActionCategory::Tabs,
                "Next Tab",
                PadAction::NextTab,
            ),
            item(
                "previousTab",
                ActionCategory::Tabs,
                "Previous Tab",
                PadAction::PreviousTab,
            ),
            item("back", ActionCategory::Tabs, "Back", PadAction::Back),
            item(
                "forward",
                ActionCategory::Tabs,
                "Forward",
                PadAction::Forward,
            ),
            item("reload", ActionCategory::Tabs, "Reload", PadAction::Reload),
            item(
                "minimize",
                ActionCategory::Tabs,
                "Minimize",
                PadAction::Minimize,
            ),
            item(
                "fullScreen",
                ActionCategory::Tabs,
                "Full Screen",
                PadAction::FullScreen,
            ),
            item(
                "switchToLastApp",
                ActionCategory::Tabs,
                "Switch to Last App",
                PadAction::SwitchToLastApp,
            ),
            item(
                "openNotes",
                ActionCategory::Open,
                "Open Notes",
                PadAction::OpenApplication {
                    bundle_identifier: "com.apple.Notes".into(),
                    name: "Notes".into(),
                },
            ),
        ]
    }
}

fn item(
    id: &'static str,
    category: ActionCategory,
    title: &'static str,
    action: PadAction,
) -> ActionCatalogItem {
    ActionCatalogItem {
        id,
        category,
        title,
        action,
    }
}

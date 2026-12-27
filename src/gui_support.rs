use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::action::ShortcutModifiers;
use crate::codec::{ConfigArchiveError, LayoutCodec};
use crate::layout::{AppSettings, PadLayout};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TriggerMode {
    #[default]
    Hold,
    Toggle,
}

impl TriggerMode {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Hold => "Hold",
            Self::Toggle => "Toggle",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CloseWindowBehavior {
    #[default]
    KeepInDock,
    MenuBarOnly,
}

impl CloseWindowBehavior {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::KeepInDock => "Keep in Dock",
            Self::MenuBarOnly => "Menu Bar Only",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomPreset {
    pub id: Uuid,
    pub name: String,
    pub layout: PadLayout,
}

impl CustomPreset {
    pub fn new(name: impl Into<String>, layout: PadLayout) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            layout,
        }
    }
}

pub struct CustomPresetLibrary;

impl CustomPresetLibrary {
    pub fn save_current(name: impl Into<String>, settings: &AppSettings) -> CustomPreset {
        let name = name.into();
        let mut snapshot = settings
            .layouts
            .iter()
            .find(|layout| layout.id == settings.default_layout_id)
            .or_else(|| settings.layouts.first())
            .cloned()
            .unwrap_or_else(|| PadLayout::new(name.clone()));
        snapshot.id = Uuid::new_v4();
        snapshot.preset_identifier = None;
        snapshot.name = name.clone();
        CustomPreset::new(name, snapshot)
    }

    pub fn rename(id: Uuid, name: impl Into<String>, settings: &mut AppSettings) {
        let name = name.into();
        if let Some(preset) = settings
            .custom_presets
            .iter_mut()
            .find(|preset| preset.id == id)
        {
            preset.name = name.clone();
            preset.layout.name = name;
        }
    }

    pub fn duplicate(id: Uuid, settings: &mut AppSettings) -> Option<CustomPreset> {
        let source = settings
            .custom_presets
            .iter()
            .find(|preset| preset.id == id)?
            .clone();
        let mut layout = source.layout;
        layout.id = Uuid::new_v4();
        let copy = CustomPreset::new(format!("{} Copy", source.name), layout);
        settings.custom_presets.push(copy.clone());
        Some(copy)
    }

    pub fn delete(id: Uuid, settings: &mut AppSettings) {
        settings.custom_presets.retain(|preset| preset.id != id);
    }
}

#[derive(Clone, Debug)]
pub struct TriggerGate {
    pub mode: TriggerMode,
    pub pad_active: bool,
    modifier_was_held: bool,
    suppress_until_release: bool,
}

impl Default for TriggerGate {
    fn default() -> Self {
        Self::new(TriggerMode::Hold)
    }
}

impl TriggerGate {
    pub fn new(mode: TriggerMode) -> Self {
        Self {
            mode,
            pad_active: false,
            modifier_was_held: false,
            suppress_until_release: false,
        }
    }

    pub fn update(&mut self, modifier_held: bool) -> bool {
        if self.suppress_until_release {
            if !modifier_held {
                self.suppress_until_release = false;
            }
            self.pad_active = false;
            self.modifier_was_held = modifier_held;
            return false;
        }
        match self.mode {
            TriggerMode::Hold => self.pad_active = modifier_held,
            TriggerMode::Toggle => {
                if modifier_held && !self.modifier_was_held {
                    self.pad_active = !self.pad_active;
                }
            }
        }
        self.modifier_was_held = modifier_held;
        self.pad_active
    }

    /// Immediately turns the pad off. Hold mode stays off until the trigger key is released.
    pub fn force_deactivate(&mut self) {
        self.pad_active = false;
        self.suppress_until_release = true;
    }

    pub fn reset(&mut self) {
        self.pad_active = false;
        self.modifier_was_held = false;
        self.suppress_until_release = false;
    }
}

pub struct URLValidation;

impl URLValidation {
    pub fn is_valid(string: &str) -> bool {
        let trimmed = string.trim();
        let Some((scheme, rest)) = trimmed.split_once("://") else {
            return false;
        };
        let scheme = scheme.to_ascii_lowercase();
        if scheme != "http" && scheme != "https" {
            return false;
        }
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        let host = host.split('@').next_back().unwrap_or(host);
        let host = host.split(':').next().unwrap_or(host);
        !host.is_empty()
    }
}

pub struct ConfigArchive;

impl ConfigArchive {
    pub fn export(settings: &AppSettings) -> Result<Vec<u8>, serde_json::Error> {
        LayoutCodec::export_settings(settings)
    }

    pub fn import_settings(data: &[u8]) -> Result<AppSettings, ConfigArchiveError> {
        let settings = LayoutCodec::import_settings(data).map_err(ConfigArchiveError::Json)?;
        if settings.layouts.is_empty() {
            return Err(ConfigArchiveError::EmptyLayouts);
        }
        Ok(settings)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityKind {
    Trigger,
    Action,
    Error,
    Info,
}

impl ActivityKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Trigger => "trigger",
            Self::Action => "action",
            Self::Error => "error",
            Self::Info => "info",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ActivityLogEntry {
    pub id: Uuid,
    pub timestamp_ms: u64,
    pub kind: ActivityKind,
    pub message: String,
}

#[derive(Clone, Debug)]
pub struct ActivityLog {
    pub entries: Vec<ActivityLogEntry>,
    pub limit: usize,
}

impl Default for ActivityLog {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            limit: 50,
        }
    }
}

impl ActivityLog {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit: limit.max(1),
        }
    }

    pub fn append(&mut self, kind: ActivityKind, message: impl Into<String>) {
        self.entries.push(ActivityLogEntry {
            id: Uuid::new_v4(),
            timestamp_ms: now_ms(),
            kind,
            message: message.into(),
        });
        if self.entries.len() > self.limit {
            let extra = self.entries.len() - self.limit;
            self.entries.drain(0..extra);
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

pub struct ShortcutFormatting;

impl ShortcutFormatting {
    pub fn display(key_code: u16, modifiers: ShortcutModifiers) -> String {
        format!("{}{}", modifiers.display_name(), Self::key_name(key_code))
    }

    pub fn key_name(key_code: u16) -> String {
        match key_code {
            0 => "A",
            1 => "S",
            2 => "D",
            3 => "F",
            4 => "H",
            5 => "G",
            6 => "Z",
            7 => "X",
            8 => "C",
            9 => "V",
            11 => "B",
            12 => "Q",
            13 => "W",
            14 => "E",
            15 => "R",
            16 => "Y",
            17 => "T",
            18 => "1",
            19 => "2",
            20 => "3",
            21 => "4",
            22 => "6",
            23 => "5",
            24 => "=",
            25 => "9",
            26 => "7",
            27 => "-",
            28 => "8",
            29 => "0",
            30 => "]",
            31 => "O",
            32 => "U",
            33 => "[",
            34 => "I",
            35 => "P",
            36 => "↩",
            37 => "L",
            38 => "J",
            39 => "'",
            40 => "K",
            41 => ";",
            42 => "\\",
            43 => ",",
            44 => "/",
            45 => "N",
            46 => "M",
            47 => ".",
            48 => "⇥",
            49 => "Space",
            50 => "`",
            51 => "⌫",
            53 => "⎋",
            96 => "F5",
            97 => "F6",
            98 => "F7",
            99 => "F3",
            100 => "F8",
            101 => "F9",
            103 => "F11",
            105 => "F13",
            107 => "F14",
            109 => "F10",
            111 => "F12",
            115 => "↖",
            116 => "⇞",
            117 => "⌦",
            119 => "↘",
            121 => "⇟",
            123 => "←",
            124 => "→",
            125 => "↓",
            126 => "↑",
            other => return format!("Key {other}"),
        }
        .to_string()
    }
}

use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

use crate::binding::SliderBinding;
use crate::button_row::{ButtonRow, PadButton};
use crate::edge::EdgeGestureSettings;
use crate::gui_support::{CloseWindowBehavior, CustomPreset, TriggerMode};
use crate::modifier::ModifierKey;
use crate::shape::{ShapeDefinition, ShapeLibrary};
use crate::slider::SliderConfiguration;
use crate::zone::{PadZone, ZoneEnablement, ZoneMetrics};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SliderSlot {
    pub binding: SliderBinding,
    #[serde(default)]
    pub configuration: SliderConfiguration,
}

impl SliderSlot {
    pub fn new(binding: SliderBinding) -> Self {
        Self {
            binding,
            configuration: SliderConfiguration::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PadLayout {
    pub id: Uuid,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset_identifier: Option<String>,
    pub zones: ZoneEnablement,
    pub metrics: ZoneMetrics,
    pub left_slider: SliderSlot,
    pub right_slider: SliderSlot,
    pub bottom_slider: SliderSlot,
    pub buttons: Vec<PadButton>,
    pub shapes: Vec<ShapeDefinition>,
}

impl PadLayout {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            preset_identifier: None,
            zones: ZoneEnablement::default(),
            metrics: ZoneMetrics::default(),
            left_slider: SliderSlot::new(SliderBinding::DisplayBrightness),
            right_slider: SliderSlot::new(SliderBinding::Volume),
            bottom_slider: SliderSlot::new(SliderBinding::None),
            buttons: Self::default_buttons(),
            shapes: ShapeLibrary::built_in_shapes(),
        }
    }

    pub fn default_buttons() -> Vec<PadButton> {
        vec![
            PadButton::new("Play/Pause", crate::action::PadAction::PlayPause)
                .with_symbol("playpause.fill"),
        ]
    }

    pub fn slider(&self, zone: PadZone) -> Option<&SliderSlot> {
        match zone {
            PadZone::LeftEdge => Some(&self.left_slider),
            PadZone::RightEdge => Some(&self.right_slider),
            PadZone::BottomEdge => Some(&self.bottom_slider),
            _ => None,
        }
    }

    pub fn slider_mut(&mut self, zone: PadZone) -> Option<&mut SliderSlot> {
        match zone {
            PadZone::LeftEdge => Some(&mut self.left_slider),
            PadZone::RightEdge => Some(&mut self.right_slider),
            PadZone::BottomEdge => Some(&mut self.bottom_slider),
            _ => None,
        }
    }
}

impl<'de> Deserialize<'de> for PadLayout {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Raw {
            id: Uuid,
            name: String,
            preset_identifier: Option<String>,
            #[serde(default)]
            zones: ZoneEnablement,
            #[serde(default)]
            metrics: ZoneMetrics,
            left_slider: Option<SliderSlot>,
            right_slider: Option<SliderSlot>,
            bottom_slider: Option<SliderSlot>,
            #[serde(default)]
            buttons: Vec<PadButton>,
            #[serde(default)]
            shapes: Vec<ShapeDefinition>,
        }
        let raw = Raw::deserialize(deserializer)?;
        let mut buttons = raw.buttons;
        buttons.truncate(ButtonRow::MAXIMUM_BUTTONS);
        Ok(Self {
            id: raw.id,
            name: raw.name,
            preset_identifier: raw.preset_identifier,
            zones: raw.zones,
            metrics: raw.metrics,
            left_slider: raw
                .left_slider
                .unwrap_or_else(|| SliderSlot::new(SliderBinding::DisplayBrightness)),
            right_slider: raw
                .right_slider
                .unwrap_or_else(|| SliderSlot::new(SliderBinding::Volume)),
            bottom_slider: raw
                .bottom_slider
                .unwrap_or_else(|| SliderSlot::new(SliderBinding::None)),
            buttons,
            shapes: raw.shapes,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppLayoutRule {
    pub id: Uuid,
    pub bundle_identifier: String,
    pub app_name: String,
    pub layout_id: Uuid,
}

impl AppLayoutRule {
    pub fn new(
        bundle_identifier: impl Into<String>,
        app_name: impl Into<String>,
        layout_id: Uuid,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            bundle_identifier: bundle_identifier.into(),
            app_name: app_name.into(),
            layout_id,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HUDMode {
    Minimal,
    #[default]
    FullPad,
    Off,
}

impl HUDMode {
    pub const ALL: [HUDMode; 3] = [Self::Minimal, Self::FullPad, Self::Off];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Minimal => "Minimal Indicator",
            Self::FullPad => "Full Pad Overlay",
            Self::Off => "Off",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HUDPosition {
    #[default]
    BottomCenter,
    NearCursor,
}

impl HUDPosition {
    pub const ALL: [HUDPosition; 2] = [Self::BottomCenter, Self::NearCursor];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::BottomCenter => "Bottom Center",
            Self::NearCursor => "Near Cursor",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub trigger_key: ModifierKey,
    pub launch_at_login: bool,
    pub haptics_enabled: bool,
    pub hud_mode: HUDMode,
    pub hud_position: HUDPosition,
    pub paused: bool,
    pub recognition_threshold: f64,
    pub default_layout_id: Uuid,
    pub layouts: Vec<PadLayout>,
    pub app_rules: Vec<AppLayoutRule>,
    pub global_shapes: Vec<ShapeDefinition>,
    pub trigger_mode: TriggerMode,
    pub close_window_behavior: CloseWindowBehavior,
    pub hud_opacity: f64,
    pub hud_scale: f64,
    pub custom_presets: Vec<CustomPreset>,
    pub freeze_cursor_while_active: bool,
    pub edge_gestures: EdgeGestureSettings,
    pub check_for_updates: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped_update_version: Option<String>,
}

impl AppSettings {
    pub fn new(
        default_layout_id: Uuid,
        layouts: Vec<PadLayout>,
        app_rules: Vec<AppLayoutRule>,
    ) -> Self {
        Self {
            trigger_key: ModifierKey::RightOption,
            launch_at_login: false,
            haptics_enabled: true,
            hud_mode: HUDMode::FullPad,
            hud_position: HUDPosition::BottomCenter,
            paused: false,
            recognition_threshold: ShapeLibrary::DEFAULT_THRESHOLD,
            default_layout_id,
            layouts,
            app_rules,
            global_shapes: ShapeLibrary::built_in_shapes(),
            trigger_mode: TriggerMode::Hold,
            close_window_behavior: CloseWindowBehavior::KeepInDock,
            hud_opacity: 1.0,
            hud_scale: 1.0,
            custom_presets: Vec::new(),
            freeze_cursor_while_active: true,
            edge_gestures: EdgeGestureSettings::default(),
            check_for_updates: true,
            skipped_update_version: None,
        }
    }

    pub fn layout_for_bundle(&self, bundle_identifier: Option<&str>) -> PadLayout {
        if let Some(bundle_identifier) = bundle_identifier {
            if let Some(rule) = self
                .app_rules
                .iter()
                .find(|rule| rule.bundle_identifier == bundle_identifier)
            {
                if let Some(layout) = self
                    .layouts
                    .iter()
                    .find(|layout| layout.id == rule.layout_id)
                {
                    return layout.clone();
                }
            }
        }
        if let Some(layout) = self
            .layouts
            .iter()
            .find(|layout| layout.id == self.default_layout_id)
        {
            return layout.clone();
        }
        self.layouts
            .first()
            .cloned()
            .unwrap_or_else(|| PadLayout::new("Default"))
    }

    pub fn default_layout(&self) -> PadLayout {
        self.layout_for_bundle(None)
    }

    pub fn apply_catalog_preset(&mut self, id: &str) -> bool {
        let Some(preset) = crate::presets::PresetCatalog::preset(id) else {
            return false;
        };
        let mut layout = preset.make_layout();
        if let Some(index) = self.layouts.iter().position(|item| {
            item.preset_identifier.as_deref() == layout.preset_identifier.as_deref()
                || item.preset_identifier.as_deref() == Some(preset.id)
                || item.name == layout.name
        }) {
            layout.id = self.layouts[index].id;
            self.layouts[index] = layout.clone();
        } else {
            self.layouts.push(layout.clone());
        }
        self.default_layout_id = layout.id;
        true
    }

    pub fn apply_custom_preset(&mut self, id: uuid::Uuid) -> bool {
        let Some(preset) = self
            .custom_presets
            .iter()
            .find(|preset| preset.id == id)
            .cloned()
        else {
            return false;
        };
        let mut layout = preset.layout;
        layout.name = preset.name;
        if let Some(index) = self
            .layouts
            .iter()
            .position(|item| item.preset_identifier.is_none() && item.name == layout.name)
        {
            layout.id = self.layouts[index].id;
            self.layouts[index] = layout.clone();
        } else {
            layout.id = uuid::Uuid::new_v4();
            self.layouts.push(layout.clone());
        }
        self.default_layout_id = layout.id;
        true
    }

    pub fn selected_preset_index(&self) -> usize {
        let default = self.default_layout();
        if let Some(custom_index) = self
            .custom_presets
            .iter()
            .position(|preset| preset.layout.id == default.id || preset.name == default.name)
        {
            return crate::presets::PresetCatalog::STARTER.len()
                + crate::presets::PresetCatalog::ALL.len()
                + custom_index;
        }
        if let Some(identifier) = default.preset_identifier.as_deref() {
            if let Some(index) = crate::presets::PresetCatalog::ALL
                .iter()
                .position(|preset| preset.id == identifier)
            {
                return crate::presets::PresetCatalog::STARTER.len() + index;
            }
            if let Some(index) = crate::presets::PresetCatalog::STARTER
                .iter()
                .position(|preset| preset.id == identifier)
            {
                return index;
            }
        }
        crate::presets::PresetCatalog::STARTER
            .iter()
            .chain(crate::presets::PresetCatalog::ALL.iter())
            .position(|preset| preset.name == default.name)
            .unwrap_or(crate::presets::PresetCatalog::STARTER.len())
    }
}

impl<'de> Deserialize<'de> for AppSettings {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Raw {
            trigger_key: Option<ModifierKey>,
            launch_at_login: Option<bool>,
            haptics_enabled: Option<bool>,
            hud_mode: Option<HUDMode>,
            hud_position: Option<HUDPosition>,
            paused: Option<bool>,
            recognition_threshold: Option<f64>,
            default_layout_id: Option<Uuid>,
            layouts: Option<Vec<PadLayout>>,
            app_rules: Option<Vec<AppLayoutRule>>,
            global_shapes: Option<Vec<ShapeDefinition>>,
            trigger_mode: Option<TriggerMode>,
            close_window_behavior: Option<CloseWindowBehavior>,
            hud_opacity: Option<f64>,
            hud_scale: Option<f64>,
            custom_presets: Option<Vec<CustomPreset>>,
            freeze_cursor_while_active: Option<bool>,
            edge_gestures: Option<EdgeGestureSettings>,
            check_for_updates: Option<bool>,
            skipped_update_version: Option<String>,
        }
        let raw = Raw::deserialize(deserializer)?;
        let layouts = raw.layouts.unwrap_or_default();
        let default_layout_id = raw
            .default_layout_id
            .or_else(|| layouts.first().map(|layout| layout.id))
            .unwrap_or_else(Uuid::new_v4);
        Ok(Self {
            trigger_key: raw.trigger_key.unwrap_or(ModifierKey::RightOption),
            launch_at_login: raw.launch_at_login.unwrap_or(false),
            haptics_enabled: raw.haptics_enabled.unwrap_or(true),
            hud_mode: raw.hud_mode.unwrap_or(HUDMode::Minimal),
            hud_position: raw.hud_position.unwrap_or(HUDPosition::BottomCenter),
            paused: raw.paused.unwrap_or(false),
            recognition_threshold: raw
                .recognition_threshold
                .unwrap_or(ShapeLibrary::DEFAULT_THRESHOLD),
            default_layout_id,
            layouts,
            app_rules: raw.app_rules.unwrap_or_default(),
            global_shapes: raw
                .global_shapes
                .unwrap_or_else(ShapeLibrary::built_in_shapes),
            trigger_mode: raw.trigger_mode.unwrap_or(TriggerMode::Hold),
            close_window_behavior: raw
                .close_window_behavior
                .unwrap_or(CloseWindowBehavior::KeepInDock),
            hud_opacity: raw.hud_opacity.unwrap_or(1.0).clamp(0.2, 1.0),
            hud_scale: raw.hud_scale.unwrap_or(1.0).clamp(0.7, 1.6),
            custom_presets: raw.custom_presets.unwrap_or_default(),
            freeze_cursor_while_active: raw.freeze_cursor_while_active.unwrap_or(true),
            edge_gestures: raw.edge_gestures.unwrap_or_default().clamped(),
            check_for_updates: raw.check_for_updates.unwrap_or(true),
            skipped_update_version: raw
                .skipped_update_version
                .filter(|version| !version.trim().is_empty()),
        })
    }
}

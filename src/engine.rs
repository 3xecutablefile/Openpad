use crate::action::PadAction;
use crate::binding::SliderBinding;
use crate::button_row::ButtonRow;
use crate::edge::EdgeCornerEngine;
use crate::geometry::{GeometryMath, PadPoint};
use crate::hud::HUDState;
use crate::layout::{AppSettings, HUDMode, PadLayout, SliderSlot};
use crate::level_hud::{level_hud_kind_for_binding, LevelHudKind};
use crate::presets::PresetCatalog;
use crate::scroll::ScrollEngine;
use crate::shape::ShapeLibrary;
use crate::slider::{SliderEngine, SliderUpdate};
use crate::trackpad::{TrackpadFrame, TrackpadTouch};
use crate::zone::{PadZone, ZoneHitTester};
use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct PadEngineOutput {
    pub suppress_pointer: bool,
    pub haptic_tick: bool,
    pub actions: Vec<PadAction>,
    pub hud: HUDState,
}

/// Hardware-independent state machine: modifier gating, zone routing,
/// slider quantization, button hover, and stroke recognition.
#[derive(Clone, Debug)]
pub struct PadEngine {
    pub settings: AppSettings,
    pub trigger_held: bool,
    pub frontmost_bundle_identifier: Option<String>,
    pub last_output: PadEngineOutput,
    slider: SliderEngine,
    scroll: ScrollEngine,
    active_zone: PadZone,
    stroke: Vec<PadPoint>,
    hovered_button_index: Option<usize>,
    captured_finger_id: Option<i32>,
    last_settled_zone: PadZone,
    last_settled_button_index: Option<usize>,
    virtual_finger: Option<PadPoint>,
    last_raw_finger: Option<PadPoint>,
    slider_virtual_axis: HashMap<PadZoneKey, f64>,
    last_raw_slider_axis: Option<f64>,
    last_slider_zone: PadZone,
    session_dirty: bool,
    edge: EdgeCornerEngine,
    prefer_default_layout: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum PadZoneKey {
    Left,
    Right,
    Bottom,
}

impl PadZoneKey {
    fn from_zone(zone: PadZone) -> Option<Self> {
        match zone {
            PadZone::LeftEdge => Some(Self::Left),
            PadZone::RightEdge => Some(Self::Right),
            PadZone::BottomEdge => Some(Self::Bottom),
            _ => None,
        }
    }
}

impl Default for PadEngine {
    fn default() -> Self {
        Self::new(PresetCatalog::factory_settings())
    }
}

impl PadEngine {
    pub fn new(settings: AppSettings) -> Self {
        let edge = EdgeCornerEngine::new(settings.edge_gestures.clone(), settings.haptics_enabled);
        Self {
            settings,
            trigger_held: false,
            frontmost_bundle_identifier: None,
            last_output: PadEngineOutput::default(),
            slider: SliderEngine::default(),
            scroll: ScrollEngine::default(),
            active_zone: PadZone::None,
            stroke: Vec::new(),
            hovered_button_index: None,
            captured_finger_id: None,
            last_settled_zone: PadZone::None,
            last_settled_button_index: None,
            virtual_finger: None,
            last_raw_finger: None,
            slider_virtual_axis: HashMap::new(),
            last_raw_slider_axis: None,
            last_slider_zone: PadZone::None,
            session_dirty: false,
            edge,
            prefer_default_layout: false,
        }
    }

    pub fn current_layout(&self) -> PadLayout {
        if self.prefer_default_layout {
            return self.settings.default_layout();
        }
        self.settings
            .layout_for_bundle(self.frontmost_bundle_identifier.as_deref())
    }

    pub fn update_settings(&mut self, settings: AppSettings) {
        self.edge
            .update_settings(settings.edge_gestures.clone(), settings.haptics_enabled);
        self.settings = settings;
        self.reset_session();
        self.edge.reset();
    }

    /// Apply a user-chosen preset immediately, even if an app rule is active.
    pub fn apply_user_preset(&mut self, settings: AppSettings) {
        self.update_settings(settings);
        self.prefer_default_layout = true;
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.settings.paused = paused;
        if paused {
            self.reset_session();
            self.edge.reset();
        }
    }

    pub fn set_frontmost_bundle_identifier(&mut self, identifier: Option<String>) {
        if self.frontmost_bundle_identifier != identifier {
            self.prefer_default_layout = false;
        }
        self.frontmost_bundle_identifier = identifier;
    }

    pub fn set_trigger_held(&mut self, held: bool) -> PadEngineOutput {
        self.trigger_held = held;
        self.edge.reset();
        if !held {
            let output = self.finish_gesture_if_needed();
            self.reset_session();
            self.last_output = output.clone();
            return output;
        }
        self.reset_session();
        let output = PadEngineOutput {
            hud: self.hud_for_idle(""),
            ..PadEngineOutput::default()
        };
        self.last_output = output.clone();
        output
    }

    pub fn cancel_edge_gesture(&mut self) -> PadEngineOutput {
        self.edge.reset();
        let output = PadEngineOutput::default();
        self.last_output = output.clone();
        output
    }

    /// Volume or display brightness while that control is actively engaged.
    /// Idle, launch, draw, buttons, and unrelated sliders return `None`.
    pub fn active_level_hud(&self) -> Option<LevelHudKind> {
        if self.settings.paused {
            return None;
        }
        if !self.trigger_held {
            return self.edge.active_level_hud();
        }
        let layout = self.current_layout();
        layout
            .slider(self.active_zone)
            .and_then(|slot| level_hud_kind_for_binding(&slot.binding))
    }

    pub fn handle_frame(&mut self, frame: &TrackpadFrame) -> PadEngineOutput {
        if self.settings.paused {
            if self.session_dirty {
                self.reset_session();
            }
            self.edge.reset();
            let output = PadEngineOutput::default();
            self.last_output = output.clone();
            return output;
        }
        if !self.trigger_held {
            if self.session_dirty {
                self.reset_session();
            }
            if self.settings.edge_gestures.enabled {
                let edge = self.edge.handle_frame(frame);
                let output = PadEngineOutput {
                    suppress_pointer: edge.suppress_pointer,
                    haptic_tick: edge.haptic_tick,
                    actions: edge.actions,
                    hud: edge.hud,
                };
                self.last_output = output.clone();
                return output;
            }
            self.edge.reset();
            let output = PadEngineOutput::default();
            self.last_output = output.clone();
            return output;
        }
        self.edge.reset();

        let mut touching = [TrackpadTouch::new(0, 0.0, 0.0); 8];
        let mut count = 0usize;
        for touch in &frame.touches {
            if touch.is_touching && touch.size >= 0.08 && count < touching.len() {
                touching[count] = *touch;
                count += 1;
            }
        }

        if count >= 2 {
            self.end_touch();
            let output = PadEngineOutput {
                hud: self.hud_for_idle("Lift extra fingers to use the pad"),
                ..PadEngineOutput::default()
            };
            self.last_output = output.clone();
            return output;
        }

        let Some(finger) = touching
            .get(..count)
            .and_then(|slice| slice.first().copied())
        else {
            let output = self.finish_gesture_if_needed();
            self.last_output = output.clone();
            return output;
        };

        if self.captured_finger_id.is_none() {
            self.captured_finger_id = Some(finger.id);
            return self.begin_gesture(finger, frame.timestamp);
        }

        if self.captured_finger_id != Some(finger.id) {
            self.end_touch();
            self.captured_finger_id = Some(finger.id);
            return self.begin_gesture(finger, frame.timestamp);
        }

        self.continue_gesture(finger, frame.timestamp)
    }

    fn begin_gesture(&mut self, finger: TrackpadTouch, timestamp: f64) -> PadEngineOutput {
        self.session_dirty = true;
        let layout = self.current_layout();
        let point = finger.point();
        let zone = ZoneHitTester::zone(
            point,
            layout.metrics,
            layout.zones,
            self.last_settled_zone,
            ZoneHitTester::DEFAULT_HYSTERESIS,
        );
        let zone_changed = zone != self.last_settled_zone && zone != PadZone::None;
        self.active_zone = zone;
        self.last_settled_zone = zone;
        self.stroke = vec![point];
        self.hovered_button_index = None;

        match zone {
            PadZone::LeftEdge | PadZone::RightEdge | PadZone::BottomEdge => {
                let Some(slot) = layout.slider(zone).cloned() else {
                    self.active_zone = PadZone::None;
                    self.last_settled_zone = PadZone::None;
                    self.virtual_finger = Some(point);
                    self.last_raw_finger = Some(point);
                    return self.passthrough_output(point);
                };
                if slot.binding == SliderBinding::None {
                    self.active_zone = PadZone::None;
                    self.last_settled_zone = PadZone::None;
                    self.virtual_finger = Some(point);
                    self.last_raw_finger = Some(point);
                    return self.passthrough_output(point);
                }
                let raw_axis = slider_axis(zone, point);
                self.last_raw_slider_axis = Some(raw_axis);
                self.last_raw_finger = Some(point);
                if slot.binding.is_scroll() {
                    self.slider.end();
                    self.virtual_finger = Some(point);
                    self.scroll = ScrollEngine::new(
                        slot.configuration.invert,
                        slot.configuration.sensitivity(),
                        zone != PadZone::BottomEdge,
                    );
                    self.scroll.begin(raw_axis, timestamp);
                    self.last_slider_zone = zone;
                    let mut output = self.slider_output(
                        zone,
                        &slot,
                        SliderUpdate {
                            steps: 0,
                            level: raw_axis,
                            did_tick: false,
                        },
                        point,
                        &layout,
                    );
                    output.haptic_tick = zone_changed && self.settings.haptics_enabled;
                    return output;
                }
                let key = PadZoneKey::from_zone(zone);
                let clutching = self.last_slider_zone == zone
                    && key
                        .and_then(|key| self.slider_virtual_axis.get(&key).copied())
                        .is_some()
                    && self.virtual_finger.is_some();
                self.scroll.end();
                self.slider = SliderEngine::new(slot.configuration);
                if clutching {
                    if let Some(preserved) =
                        key.and_then(|key| self.slider_virtual_axis.get(&key).copied())
                    {
                        self.slider.begin(preserved);
                    }
                } else {
                    if let Some(key) = key {
                        self.slider_virtual_axis.insert(key, raw_axis);
                    }
                    self.virtual_finger = Some(point);
                    self.slider.begin(raw_axis);
                }
                self.last_slider_zone = zone;
                let axis = key
                    .and_then(|key| self.slider_virtual_axis.get(&key).copied())
                    .unwrap_or(raw_axis);
                let level = displayed_slider_level(&slot, axis);
                let mut output = self.slider_output(
                    zone,
                    &slot,
                    SliderUpdate {
                        steps: 0,
                        level,
                        did_tick: false,
                    },
                    self.virtual_finger.unwrap_or(point),
                    &layout,
                );
                output.haptic_tick = zone_changed && self.settings.haptics_enabled;
                output
            }
            PadZone::TopButtons => {
                self.virtual_finger = Some(point);
                self.last_raw_finger = Some(point);
                self.hovered_button_index = ButtonRow::button_index(
                    point.x,
                    &layout.buttons,
                    self.last_settled_button_index,
                    ButtonRow::DEFAULT_HYSTERESIS,
                );
                self.last_settled_button_index = self.hovered_button_index;
                let mut output = self.button_output(&layout, point, false);
                output.haptic_tick = (zone_changed || self.hovered_button_index.is_some())
                    && self.settings.haptics_enabled;
                output
            }
            PadZone::MiddleDraw => {
                self.virtual_finger = Some(point);
                self.last_raw_finger = Some(point);
                let mut output = self.draw_output(&layout, point, None);
                output.haptic_tick = zone_changed && self.settings.haptics_enabled;
                output
            }
            PadZone::None => {
                self.virtual_finger = Some(point);
                self.last_raw_finger = Some(point);
                self.passthrough_output(point)
            }
        }
    }

    fn continue_gesture(&mut self, finger: TrackpadTouch, timestamp: f64) -> PadEngineOutput {
        self.session_dirty = true;
        let layout = self.current_layout();
        let point = finger.point();
        match self.active_zone {
            PadZone::LeftEdge | PadZone::RightEdge | PadZone::BottomEdge => {
                let Some(slot) = layout.slider(self.active_zone).cloned() else {
                    return self.passthrough_output(point);
                };
                if slot.binding.is_scroll() {
                    return self.continue_scroll(point, timestamp, &slot, &layout);
                }
                let raw_axis = slider_axis(self.active_zone, point);
                let previous_raw = self.last_raw_slider_axis.unwrap_or(raw_axis);
                let key = PadZoneKey::from_zone(self.active_zone);
                let previous_virtual = key
                    .and_then(|key| self.slider_virtual_axis.get(&key).copied())
                    .unwrap_or(raw_axis);
                let virtual_axis =
                    GeometryMath::clamp(previous_virtual + (raw_axis - previous_raw));
                if let Some(key) = key {
                    self.slider_virtual_axis.insert(key, virtual_axis);
                }
                self.last_raw_slider_axis = Some(raw_axis);
                self.virtual_finger = Some(self.clutched_finger(point));
                self.last_raw_finger = Some(point);
                let update = self.slider.update(virtual_axis);
                let mut actions = Vec::new();
                if update.steps != 0 {
                    let direction = if update.steps > 0 { 1 } else { -1 };
                    for _ in 0..update.steps.abs() {
                        let action = slot.binding.action_for(direction);
                        if action != PadAction::None {
                            actions.push(action);
                        }
                    }
                }
                let mut output = self.slider_output(
                    self.active_zone,
                    &slot,
                    update,
                    self.virtual_finger.unwrap_or(point),
                    &layout,
                );
                output.actions = actions;
                output
            }
            PadZone::TopButtons => {
                let previous_button = self.hovered_button_index;
                if point.y < 1.0 - layout.metrics.top_height - 0.04 {
                    self.hovered_button_index = None;
                } else {
                    self.hovered_button_index = ButtonRow::button_index(
                        point.x,
                        &layout.buttons,
                        self.hovered_button_index.or(self.last_settled_button_index),
                        ButtonRow::DEFAULT_HYSTERESIS,
                    );
                }
                self.last_settled_button_index = self.hovered_button_index;
                let mut output = self.button_output(&layout, point, false);
                if self.hovered_button_index != previous_button
                    && self.hovered_button_index.is_some()
                {
                    output.haptic_tick = self.settings.haptics_enabled;
                }
                output
            }
            PadZone::MiddleDraw => {
                if self
                    .stroke
                    .last()
                    .map(|last| last.distance(point))
                    .unwrap_or(1.0)
                    > 0.004
                {
                    self.stroke.push(point);
                }
                self.draw_output(&layout, point, None)
            }
            PadZone::None => self.passthrough_output(point),
        }
    }

    fn finish_gesture_if_needed(&mut self) -> PadEngineOutput {
        let layout = self.current_layout();
        let output = match self.active_zone {
            PadZone::TopButtons => {
                if let Some(index) = self.hovered_button_index {
                    if let Some(button) = layout.buttons.get(index) {
                        let mut hud = self.hud_for_idle("");
                        hud.title = button.label.clone();
                        hud.subtitle = if button.is_enabled {
                            button.action.display_name()
                        } else {
                            "Disabled".into()
                        };
                        hud.hovered_button = Some(button.label.clone());
                        hud.hovered_action = Some(if button.is_enabled {
                            button.action.display_name()
                        } else {
                            "Disabled".into()
                        });
                        hud.hovered_symbol = button.symbol_name.clone();
                        hud.hovered_button_index = Some(index);
                        hud.confirmation_flash =
                            button.is_enabled && button.action != PadAction::None;
                        let actions = if button.is_enabled {
                            vec![button.action.clone()]
                        } else {
                            Vec::new()
                        };
                        PadEngineOutput {
                            suppress_pointer: false,
                            haptic_tick: button.is_enabled && self.settings.haptics_enabled,
                            actions,
                            hud,
                        }
                    } else {
                        PadEngineOutput {
                            hud: self.hud_for_idle(""),
                            ..PadEngineOutput::default()
                        }
                    }
                } else {
                    PadEngineOutput {
                        hud: self.hud_for_idle(""),
                        ..PadEngineOutput::default()
                    }
                }
            }
            PadZone::MiddleDraw => {
                let shapes = if layout.shapes.is_empty() {
                    self.settings.global_shapes.clone()
                } else {
                    layout.shapes.clone()
                };
                if let Some(matched) = ShapeLibrary::match_stroke(
                    &self.stroke,
                    &shapes,
                    self.settings.recognition_threshold,
                ) {
                    let mut hud = self.hud_for_idle("");
                    hud.title = matched.shape.name.clone();
                    hud.subtitle = matched.shape.action.display_name();
                    hud.stroke = self.stroke.clone();
                    hud.matched_shape = Some(matched.shape.name.clone());
                    hud.hovered_action = Some(matched.shape.action.display_name());
                    hud.confirmation_flash = matched.shape.action != PadAction::None;
                    PadEngineOutput {
                        suppress_pointer: false,
                        haptic_tick: self.settings.haptics_enabled,
                        actions: vec![matched.shape.action],
                        hud,
                    }
                } else {
                    let mut hud = self.hud_for_idle("");
                    hud.stroke = self.stroke.clone();
                    hud.subtitle = if self.stroke.len() > 4 {
                        "No match".into()
                    } else {
                        String::new()
                    };
                    PadEngineOutput {
                        hud,
                        ..PadEngineOutput::default()
                    }
                }
            }
            _ => PadEngineOutput {
                hud: if self.trigger_held && !self.settings.paused {
                    self.hud_for_idle("")
                } else {
                    HUDState::hidden()
                },
                ..PadEngineOutput::default()
            },
        };
        self.reset_gesture();
        output
    }

    fn continue_scroll(
        &mut self,
        point: PadPoint,
        timestamp: f64,
        slot: &SliderSlot,
        layout: &PadLayout,
    ) -> PadEngineOutput {
        let zone = ZoneHitTester::zone(
            point,
            layout.metrics,
            layout.zones,
            self.active_zone,
            ZoneHitTester::DEFAULT_HYSTERESIS,
        );
        self.virtual_finger = Some(point);
        self.last_raw_finger = Some(point);
        if zone != self.active_zone {
            self.scroll.end();
            let mut output = self.slider_output(
                self.active_zone,
                slot,
                SliderUpdate {
                    steps: 0,
                    level: slider_axis(self.active_zone, point),
                    did_tick: false,
                },
                point,
                layout,
            );
            output.suppress_pointer = true;
            return output;
        }
        let axis = slider_axis(self.active_zone, point);
        self.last_raw_slider_axis = Some(axis);
        let tick = self.scroll.update(axis, timestamp);
        let mut output = self.slider_output(
            self.active_zone,
            slot,
            SliderUpdate {
                steps: 0,
                level: axis,
                did_tick: !tick.is_zero(),
            },
            point,
            layout,
        );
        if let Some(action) = tick.action() {
            output.actions.push(action);
        }
        output.haptic_tick = false;
        output
    }

    fn clutched_finger(&self, raw: PadPoint) -> PadPoint {
        match (self.last_raw_finger, self.virtual_finger) {
            (Some(last_raw), Some(virtual_finger)) => {
                virtual_finger.applying(raw.x - last_raw.x, raw.y - last_raw.y)
            }
            _ => raw,
        }
    }

    fn slider_output(
        &self,
        zone: PadZone,
        slot: &SliderSlot,
        update: SliderUpdate,
        finger: PadPoint,
        layout: &PadLayout,
    ) -> PadEngineOutput {
        let mut hud = HUDState {
            is_visible: self.settings.hud_mode != HUDMode::Off,
            mode: self.settings.hud_mode,
            title: slot.binding.display_name().to_string(),
            subtitle: layout.name.clone(),
            slider_level: if slot.binding.is_continuous_level() {
                Some(update.level)
            } else {
                None
            },
            finger: Some(finger),
            active_zone: zone,
            layout: Some(layout.clone()),
            hovered_action: Some(slot.binding.display_name().to_string()),
            ..HUDState::hidden()
        };
        if self.settings.hud_mode == HUDMode::Off {
            hud.is_visible = false;
        }
        PadEngineOutput {
            suppress_pointer: true,
            haptic_tick: update.did_tick && self.settings.haptics_enabled,
            actions: Vec::new(),
            hud,
        }
    }

    fn button_output(&self, layout: &PadLayout, finger: PadPoint, fire: bool) -> PadEngineOutput {
        let hovered = self
            .hovered_button_index
            .and_then(|index| layout.buttons.get(index));
        let label = hovered
            .map(|button| button.label.clone())
            .unwrap_or_else(|| "Buttons".into());
        let mut hud = HUDState {
            is_visible: self.settings.hud_mode != HUDMode::Off,
            mode: self.settings.hud_mode,
            title: label,
            subtitle: hovered
                .map(|button| {
                    if button.is_enabled {
                        button.action.display_name()
                    } else {
                        "Disabled".into()
                    }
                })
                .unwrap_or_else(|| layout.name.clone()),
            hovered_button: hovered.map(|button| button.label.clone()),
            finger: Some(finger),
            active_zone: PadZone::TopButtons,
            layout: Some(layout.clone()),
            hovered_action: hovered.map(|button| {
                if button.is_enabled {
                    button.action.display_name()
                } else {
                    "Disabled".into()
                }
            }),
            hovered_symbol: hovered.and_then(|button| button.symbol_name.clone()),
            hovered_button_index: self.hovered_button_index,
            ..HUDState::hidden()
        };
        if self.settings.hud_mode == HUDMode::Off {
            hud.is_visible = false;
        }
        let actions = if fire {
            self.hovered_button_index
                .and_then(|index| layout.buttons.get(index))
                .map(|button| vec![button.action.clone()])
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        PadEngineOutput {
            suppress_pointer: true,
            haptic_tick: fire && self.settings.haptics_enabled,
            actions,
            hud,
        }
    }

    fn draw_output(
        &self,
        layout: &PadLayout,
        finger: PadPoint,
        matched: Option<&str>,
    ) -> PadEngineOutput {
        let mut hud = HUDState {
            is_visible: self.settings.hud_mode != HUDMode::Off,
            mode: self.settings.hud_mode,
            title: matched.unwrap_or("Draw").to_string(),
            subtitle: layout.name.clone(),
            stroke: self.stroke.clone(),
            matched_shape: matched.map(str::to_string),
            finger: Some(finger),
            active_zone: PadZone::MiddleDraw,
            layout: Some(layout.clone()),
            hovered_action: Some(matched.unwrap_or("Draw a shape, then lift").to_string()),
            ..HUDState::hidden()
        };
        if self.settings.hud_mode == HUDMode::Off {
            hud.is_visible = false;
        }
        PadEngineOutput {
            suppress_pointer: true,
            hud,
            ..PadEngineOutput::default()
        }
    }

    fn passthrough_output(&self, finger: PadPoint) -> PadEngineOutput {
        let mut hud = self.hud_for_idle("");
        hud.finger = Some(finger);
        hud.active_zone = PadZone::None;
        hud.hovered_action = Some("This zone is off — lift and try another".into());
        PadEngineOutput {
            suppress_pointer: false,
            hud,
            ..PadEngineOutput::default()
        }
    }

    fn hud_for_idle(&self, subtitle: &str) -> HUDState {
        if !self.trigger_held || self.settings.paused || self.settings.hud_mode == HUDMode::Off {
            return HUDState::hidden();
        }
        let layout = self.current_layout();
        let hint = if subtitle.is_empty() {
            self.idle_hint()
        } else {
            subtitle.to_string()
        };
        HUDState {
            is_visible: true,
            mode: self.settings.hud_mode,
            title: layout.name.clone(),
            subtitle: hint.clone(),
            layout: Some(layout),
            hovered_action: Some(hint),
            ..HUDState::hidden()
        }
    }

    fn idle_hint(&self) -> String {
        if self.settings.trigger_mode == crate::gui_support::TriggerMode::Toggle {
            "Pad on — slide, tap, or draw. Esc to exit.".into()
        } else {
            format!(
                "Hold {} · slide, tap, or draw",
                self.settings.trigger_key.display_name()
            )
        }
    }

    fn end_touch(&mut self) {
        self.slider.end();
        self.scroll.end();
        self.active_zone = PadZone::None;
        self.stroke.clear();
        self.hovered_button_index = None;
        self.captured_finger_id = None;
        self.last_raw_finger = None;
        self.last_raw_slider_axis = None;
    }

    fn reset_gesture(&mut self) {
        self.end_touch();
    }

    fn reset_session(&mut self) {
        self.end_touch();
        self.last_settled_zone = PadZone::None;
        self.last_settled_button_index = None;
        self.virtual_finger = None;
        self.slider_virtual_axis.clear();
        self.last_slider_zone = PadZone::None;
        self.session_dirty = false;
    }
}

fn slider_axis(zone: PadZone, point: PadPoint) -> f64 {
    match zone {
        PadZone::BottomEdge => point.x,
        _ => point.y,
    }
}

fn displayed_slider_level(slot: &SliderSlot, axis: f64) -> f64 {
    if slot.configuration.invert {
        1.0 - axis
    } else {
        axis
    }
}

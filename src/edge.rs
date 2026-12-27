use serde::{Deserialize, Serialize};

use crate::action::PadAction;
use crate::binding::SliderBinding;
use crate::geometry::{GeometryMath, PadPoint};
use crate::hud::HUDState;
use crate::level_hud::{level_hud_kind_for_binding, LevelHudKind};
use crate::scroll::ScrollEngine;
use crate::slider::{SliderConfiguration, SliderEngine};
use crate::trackpad::{TrackpadFrame, TrackpadTouch};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeGestureSettings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_edge_width")]
    pub edge_width: f64,
    #[serde(default = "default_corner_size")]
    pub corner_size: f64,
    #[serde(default = "default_sensitivity")]
    pub sensitivity: f64,
    #[serde(default = "default_top_left")]
    pub top_left: PadAction,
    #[serde(default = "default_top_right")]
    pub top_right: PadAction,
    #[serde(default = "default_bottom_left")]
    pub bottom_left: PadAction,
    #[serde(default = "default_bottom_right")]
    pub bottom_right: PadAction,
    #[serde(default = "default_left_binding")]
    pub left: SliderBinding,
    #[serde(default = "default_right_binding")]
    pub right: SliderBinding,
    #[serde(default = "default_top_binding")]
    pub top: SliderBinding,
    #[serde(default = "default_bottom_binding")]
    pub bottom: SliderBinding,
}

fn default_edge_width() -> f64 {
    0.08
}
fn default_corner_size() -> f64 {
    0.14
}
fn default_sensitivity() -> f64 {
    1.0
}
fn default_top_left() -> PadAction {
    PadAction::MissionControl
}
fn default_top_right() -> PadAction {
    PadAction::Mute
}
fn default_bottom_left() -> PadAction {
    PadAction::LockScreen
}
fn default_bottom_right() -> PadAction {
    PadAction::Spotlight
}
fn default_left_binding() -> SliderBinding {
    SliderBinding::DisplayBrightness
}
fn default_right_binding() -> SliderBinding {
    SliderBinding::Volume
}
fn default_top_binding() -> SliderBinding {
    SliderBinding::KeyboardBrightness
}
fn default_bottom_binding() -> SliderBinding {
    SliderBinding::MediaScrub
}

impl Default for EdgeGestureSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            edge_width: default_edge_width(),
            corner_size: default_corner_size(),
            sensitivity: default_sensitivity(),
            top_left: default_top_left(),
            top_right: default_top_right(),
            bottom_left: default_bottom_left(),
            bottom_right: default_bottom_right(),
            left: default_left_binding(),
            right: default_right_binding(),
            top: default_top_binding(),
            bottom: default_bottom_binding(),
        }
    }
}

impl EdgeGestureSettings {
    pub fn clamped(mut self) -> Self {
        self.edge_width = self.edge_width.clamp(0.03, 0.20);
        self.corner_size = self.corner_size.clamp(0.08, 0.28);
        self.sensitivity = self.sensitivity.clamp(0.25, 4.0);
        self
    }

    pub fn corner_action(&self, region: EdgeRegion) -> PadAction {
        match region {
            EdgeRegion::TopLeft => self.top_left.clone(),
            EdgeRegion::TopRight => self.top_right.clone(),
            EdgeRegion::BottomLeft => self.bottom_left.clone(),
            EdgeRegion::BottomRight => self.bottom_right.clone(),
            _ => PadAction::None,
        }
    }

    pub fn edge_binding(&self, region: EdgeRegion) -> SliderBinding {
        match region {
            EdgeRegion::Left => self.left.clone(),
            EdgeRegion::Right => self.right.clone(),
            EdgeRegion::Top => self.top.clone(),
            EdgeRegion::Bottom => self.bottom.clone(),
            _ => SliderBinding::None,
        }
    }

    pub fn set_edge_binding(&mut self, region: EdgeRegion, binding: SliderBinding) {
        match region {
            EdgeRegion::Left => self.left = binding,
            EdgeRegion::Right => self.right = binding,
            EdgeRegion::Top => self.top = binding,
            EdgeRegion::Bottom => self.bottom = binding,
            _ => {}
        }
    }

    pub fn cycle_edge(&mut self, region: EdgeRegion) {
        let next = crate::ui::next_slider_binding(&self.edge_binding(region));
        self.set_edge_binding(region, next);
    }

    pub fn cycle_corner(&mut self, region: EdgeRegion) {
        let next = next_corner_action(&self.corner_action(region));
        match region {
            EdgeRegion::TopLeft => self.top_left = next,
            EdgeRegion::TopRight => self.top_right = next,
            EdgeRegion::BottomLeft => self.bottom_left = next,
            EdgeRegion::BottomRight => self.bottom_right = next,
            _ => {}
        }
    }

    pub fn step_size(&self) -> f64 {
        (0.04 / self.sensitivity.max(0.25)).clamp(0.01, 0.12)
    }
}

pub fn next_corner_action(current: &PadAction) -> PadAction {
    const CHOICES: [PadAction; 8] = [
        PadAction::MissionControl,
        PadAction::Mute,
        PadAction::LockScreen,
        PadAction::Spotlight,
        PadAction::PlayPause,
        PadAction::ShowDesktop,
        PadAction::Screenshot,
        PadAction::None,
    ];
    let index = CHOICES
        .iter()
        .position(|choice| choice == current)
        .unwrap_or(CHOICES.len() - 1);
    CHOICES[(index + 1) % CHOICES.len()].clone()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EdgeRegion {
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    #[default]
    None,
}

impl EdgeRegion {
    pub fn is_corner(self) -> bool {
        matches!(
            self,
            Self::TopLeft | Self::TopRight | Self::BottomLeft | Self::BottomRight
        )
    }

    pub fn is_edge(self) -> bool {
        matches!(self, Self::Left | Self::Right | Self::Top | Self::Bottom)
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Left => "Left Edge",
            Self::Right => "Right Edge",
            Self::Top => "Top Edge",
            Self::Bottom => "Bottom Edge",
            Self::TopLeft => "Top Left",
            Self::TopRight => "Top Right",
            Self::BottomLeft => "Bottom Left",
            Self::BottomRight => "Bottom Right",
            Self::None => "None",
        }
    }
}

pub struct EdgeHitTester;

impl EdgeHitTester {
    pub fn region(point: PadPoint, settings: &EdgeGestureSettings) -> EdgeRegion {
        let settings = settings.clone().clamped();
        let x = GeometryMath::clamp(point.x);
        let y = GeometryMath::clamp(point.y);
        let corner = settings.corner_size;
        let edge = settings.edge_width;
        let left = x <= corner;
        let right = x >= 1.0 - corner;
        let bottom = y <= corner;
        let top = y >= 1.0 - corner;
        if left && top {
            return EdgeRegion::TopLeft;
        }
        if right && top {
            return EdgeRegion::TopRight;
        }
        if left && bottom {
            return EdgeRegion::BottomLeft;
        }
        if right && bottom {
            return EdgeRegion::BottomRight;
        }
        if x <= edge {
            return EdgeRegion::Left;
        }
        if x >= 1.0 - edge {
            return EdgeRegion::Right;
        }
        if y >= 1.0 - edge {
            return EdgeRegion::Top;
        }
        if y <= edge {
            return EdgeRegion::Bottom;
        }
        EdgeRegion::None
    }
}

#[derive(Clone, Debug, Default)]
pub struct EdgeEngineOutput {
    pub suppress_pointer: bool,
    pub haptic_tick: bool,
    pub actions: Vec<PadAction>,
    pub hud: HUDState,
}

#[derive(Clone, Debug)]
enum GestureState {
    Idle,
    Candidate {
        finger_id: i32,
        start: PadPoint,
        last: PadPoint,
        start_time: f64,
        region: EdgeRegion,
    },
    Sliding {
        finger_id: i32,
        region: EdgeRegion,
        last_axis: f64,
    },
    Spent,
}

/// Always-on Brink-style edge sliders and corner double-taps.
/// Pad mode must not call this; the host engine suppresses it while the pad is engaged.
#[derive(Clone, Debug)]
pub struct EdgeCornerEngine {
    pub settings: EdgeGestureSettings,
    pub haptics_enabled: bool,
    state: GestureState,
    slider: SliderEngine,
    scroll: ScrollEngine,
    last_tap_region: EdgeRegion,
    last_tap_time: f64,
}

impl Default for EdgeCornerEngine {
    fn default() -> Self {
        Self::new(EdgeGestureSettings::default(), true)
    }
}

impl EdgeCornerEngine {
    pub const DOUBLE_TAP_INTERVAL: f64 = 0.40;
    pub const TAP_MAX_TRAVEL: f64 = 0.035;
    pub const TAP_MAX_DURATION: f64 = 0.28;
    pub const SLIDE_START: f64 = 0.028;

    pub fn new(settings: EdgeGestureSettings, haptics_enabled: bool) -> Self {
        Self {
            settings: settings.clamped(),
            haptics_enabled,
            state: GestureState::Idle,
            slider: SliderEngine::default(),
            scroll: ScrollEngine::default(),
            last_tap_region: EdgeRegion::None,
            last_tap_time: 0.0,
        }
    }

    pub fn update_settings(&mut self, settings: EdgeGestureSettings, haptics_enabled: bool) {
        self.settings = settings.clamped();
        self.haptics_enabled = haptics_enabled;
        self.reset();
    }

    pub fn reset(&mut self) {
        self.state = GestureState::Idle;
        self.slider.end();
        self.scroll.end();
    }

    pub fn active_level_hud(&self) -> Option<LevelHudKind> {
        match self.state {
            GestureState::Sliding { region, .. } => {
                level_hud_kind_for_binding(&self.settings.edge_binding(region))
            }
            _ => None,
        }
    }

    pub fn handle_frame(&mut self, frame: &TrackpadFrame) -> EdgeEngineOutput {
        if !self.settings.enabled {
            self.reset();
            return EdgeEngineOutput::default();
        }

        let touching: Vec<TrackpadTouch> = frame
            .touches
            .iter()
            .copied()
            .filter(|touch| touch.is_touching && (touch.size >= 0.02 || touch.size == 0.0))
            .collect();

        if touching.len() >= 2 {
            self.slider.end();
            self.scroll.end();
            self.state = GestureState::Spent;
            return EdgeEngineOutput::default();
        }

        let Some(finger) = touching.first().copied() else {
            return self.finish(frame.timestamp);
        };

        if matches!(self.state, GestureState::Spent) {
            return EdgeEngineOutput::default();
        }

        match self.state.clone() {
            GestureState::Idle => self.begin(finger, frame.timestamp),
            GestureState::Candidate {
                finger_id,
                start,
                start_time,
                region,
                ..
            } => {
                if finger.id != finger_id {
                    self.state = GestureState::Spent;
                    return EdgeEngineOutput::default();
                }
                self.continue_candidate(finger, start, start_time, region, frame.timestamp)
            }
            GestureState::Sliding {
                finger_id,
                region,
                last_axis,
            } => {
                if finger.id != finger_id {
                    self.state = GestureState::Spent;
                    self.slider.end();
                    self.scroll.end();
                    return EdgeEngineOutput::default();
                }
                self.continue_slide(finger, region, last_axis, frame.timestamp)
            }
            GestureState::Spent => EdgeEngineOutput::default(),
        }
    }

    fn begin(&mut self, finger: TrackpadTouch, timestamp: f64) -> EdgeEngineOutput {
        let point = finger.point();
        let region = EdgeHitTester::region(point, &self.settings);
        if region == EdgeRegion::None {
            return EdgeEngineOutput::default();
        }
        self.state = GestureState::Candidate {
            finger_id: finger.id,
            start: point,
            last: point,
            start_time: timestamp,
            region,
        };
        EdgeEngineOutput::default()
    }

    fn continue_candidate(
        &mut self,
        finger: TrackpadTouch,
        start: PadPoint,
        start_time: f64,
        region: EdgeRegion,
        timestamp: f64,
    ) -> EdgeEngineOutput {
        let point = finger.point();
        let travel = start.distance(point);
        if let Some(slide_region) = slide_region_for(region, start, point, &self.settings) {
            if axis_travel(slide_region, start, point)
                >= Self::SLIDE_START / self.settings.sensitivity.max(0.25)
            {
                return self.start_slide(finger, slide_region, start, timestamp);
            }
        }
        if travel > Self::TAP_MAX_TRAVEL * 2.5
            && EdgeHitTester::region(point, &self.settings) == EdgeRegion::None
        {
            self.state = GestureState::Spent;
        } else if let GestureState::Candidate { last, .. } = &mut self.state {
            *last = point;
        }
        let _ = start_time;
        EdgeEngineOutput::default()
    }

    fn start_slide(
        &mut self,
        finger: TrackpadTouch,
        region: EdgeRegion,
        start: PadPoint,
        timestamp: f64,
    ) -> EdgeEngineOutput {
        let start_axis = axis_for(region, start);
        let axis = axis_for(region, finger.point());
        let binding = self.settings.edge_binding(region);
        if binding.is_scroll() {
            self.slider.end();
            self.scroll = ScrollEngine::new(
                false,
                self.settings.sensitivity,
                matches!(region, EdgeRegion::Left | EdgeRegion::Right),
            );
            self.scroll.begin(start_axis, timestamp);
        } else {
            self.scroll.end();
            self.slider =
                SliderEngine::new(SliderConfiguration::new(self.settings.step_size(), false));
            self.slider.begin(start_axis);
        }
        self.state = GestureState::Sliding {
            finger_id: finger.id,
            region,
            last_axis: start_axis,
        };
        let mut output = self.continue_slide(finger, region, start_axis, timestamp);
        if !output.haptic_tick {
            output.haptic_tick = self.haptics_enabled;
        }
        let _ = axis;
        output
    }

    fn continue_slide(
        &mut self,
        finger: TrackpadTouch,
        region: EdgeRegion,
        _last_axis: f64,
        timestamp: f64,
    ) -> EdgeEngineOutput {
        let binding = self.settings.edge_binding(region);
        if binding.is_scroll() {
            return self.continue_scroll_slide(finger, region, timestamp);
        }
        let axis = axis_for(region, finger.point());
        let update = self.slider.update(axis);
        let mut actions = Vec::new();
        if update.steps != 0 {
            let direction = if update.steps > 0 { 1 } else { -1 };
            let binding = self.settings.edge_binding(region);
            for _ in 0..update.steps.abs() {
                let action = binding.action_for(direction);
                if action != PadAction::None {
                    actions.push(action);
                }
            }
        }
        self.state = GestureState::Sliding {
            finger_id: finger.id,
            region,
            last_axis: axis,
        };
        EdgeEngineOutput {
            suppress_pointer: true,
            haptic_tick: update.did_tick && self.haptics_enabled,
            actions,
            hud: HUDState::hidden(),
        }
    }

    fn continue_scroll_slide(
        &mut self,
        finger: TrackpadTouch,
        region: EdgeRegion,
        timestamp: f64,
    ) -> EdgeEngineOutput {
        let point = finger.point();
        let current = EdgeHitTester::region(point, &self.settings);
        let axis = axis_for(region, point);
        self.state = GestureState::Sliding {
            finger_id: finger.id,
            region,
            last_axis: axis,
        };
        if current == EdgeRegion::None {
            self.scroll.end();
            return EdgeEngineOutput {
                suppress_pointer: true,
                hud: HUDState::hidden(),
                ..EdgeEngineOutput::default()
            };
        }
        let tick = self.scroll.update(axis, timestamp);
        let mut actions = Vec::new();
        if let Some(action) = tick.action() {
            actions.push(action);
        }
        EdgeEngineOutput {
            suppress_pointer: true,
            haptic_tick: false,
            actions,
            hud: HUDState::hidden(),
        }
    }

    fn finish(&mut self, timestamp: f64) -> EdgeEngineOutput {
        let output = match self.state.clone() {
            GestureState::Candidate {
                start,
                last,
                start_time,
                region,
                ..
            } => {
                let duration = (timestamp - start_time).abs();
                let travel = start.distance(last);
                if region.is_corner()
                    && duration <= Self::TAP_MAX_DURATION.max(0.01)
                    && travel <= Self::TAP_MAX_TRAVEL
                {
                    self.register_tap(region, timestamp, start)
                } else {
                    EdgeEngineOutput::default()
                }
            }
            GestureState::Sliding { .. } => EdgeEngineOutput::default(),
            _ => EdgeEngineOutput::default(),
        };
        self.slider.end();
        self.scroll.end();
        self.state = GestureState::Idle;
        output
    }

    fn register_tap(
        &mut self,
        region: EdgeRegion,
        timestamp: f64,
        _start: PadPoint,
    ) -> EdgeEngineOutput {
        let is_double = self.last_tap_region == region
            && timestamp - self.last_tap_time <= Self::DOUBLE_TAP_INTERVAL
            && timestamp >= self.last_tap_time;
        if is_double {
            self.last_tap_region = EdgeRegion::None;
            self.last_tap_time = 0.0;
            let action = self.settings.corner_action(region);
            let actions = if action == PadAction::None {
                Vec::new()
            } else {
                vec![action]
            };
            EdgeEngineOutput {
                haptic_tick: self.haptics_enabled && !actions.is_empty(),
                actions,
                ..EdgeEngineOutput::default()
            }
        } else {
            self.last_tap_region = region;
            self.last_tap_time = timestamp;
            EdgeEngineOutput::default()
        }
    }
}

fn axis_for(region: EdgeRegion, point: PadPoint) -> f64 {
    match region {
        EdgeRegion::Top | EdgeRegion::Bottom => point.x,
        _ => point.y,
    }
}

fn axis_travel(region: EdgeRegion, start: PadPoint, point: PadPoint) -> f64 {
    (axis_for(region, point) - axis_for(region, start)).abs()
}

fn slide_region_for(
    start_region: EdgeRegion,
    start: PadPoint,
    point: PadPoint,
    settings: &EdgeGestureSettings,
) -> Option<EdgeRegion> {
    if start_region.is_edge() {
        return Some(start_region);
    }
    if !start_region.is_corner() {
        return None;
    }
    let dx = (point.x - start.x).abs();
    let dy = (point.y - start.y).abs();
    let region = if dx >= dy {
        match start_region {
            EdgeRegion::TopLeft | EdgeRegion::TopRight => EdgeRegion::Top,
            EdgeRegion::BottomLeft | EdgeRegion::BottomRight => EdgeRegion::Bottom,
            other => other,
        }
    } else {
        match start_region {
            EdgeRegion::TopLeft | EdgeRegion::BottomLeft => EdgeRegion::Left,
            EdgeRegion::TopRight | EdgeRegion::BottomRight => EdgeRegion::Right,
            other => other,
        }
    };
    let current = EdgeHitTester::region(point, settings);
    if current == region || current == start_region || current.is_edge() {
        Some(region)
    } else {
        None
    }
}

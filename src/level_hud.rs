//! Hardware-independent layout, fill, and hide-timer rules for the volume /
//! brightness level HUD. AppKit uses these values; tests drive them directly.

use crate::action::PadAction;
use crate::binding::SliderBinding;
use crate::geometry::PadRect;

/// Compact pill size that stays inside the requested 38–44 × 148–168 pt range.
pub const LEVEL_HUD_WIDTH: f64 = 42.0;
pub const LEVEL_HUD_HEIGHT: f64 = 158.0;
/// Inset from the right edge of `visibleFrame`, inside the 16–20 pt range.
pub const LEVEL_HUD_RIGHT_INSET: f64 = 18.0;
/// Hide after this much idle time once volume/brightness adjustments stop.
pub const LEVEL_HUD_HIDE_DELAY_SECS: f64 = 0.9;
pub const LEVEL_HUD_FADE_SECS: f64 = 0.16;

/// Volume and display brightness are the only controls that own this HUD.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelHudKind {
    Volume,
    Brightness,
}

/// Live presentation for one show/update of the right-edge pill.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LevelHudPresentation {
    pub kind: LevelHudKind,
    pub level: f64,
    pub muted: bool,
}

impl LevelHudPresentation {
    pub fn new(kind: LevelHudKind, level: f64, muted: bool) -> Self {
        Self {
            kind,
            level: clamp_level(level),
            muted: muted && kind == LevelHudKind::Volume,
        }
    }

    pub fn fill_ratio(self) -> f64 {
        fill_ratio(self.level, self.muted)
    }

    pub fn symbol_name(self) -> &'static str {
        match (self.kind, self.muted || self.level <= 0.001) {
            (LevelHudKind::Volume, true) => "speaker.slash.fill",
            (LevelHudKind::Volume, false) => "speaker.wave.2.fill",
            (LevelHudKind::Brightness, _) => "sun.max.fill",
        }
    }
}

/// Clamp a live system level into `0.0..=1.0`. Non-finite values become 0.
pub fn clamp_level(level: f64) -> f64 {
    if !level.is_finite() {
        0.0
    } else {
        level.clamp(0.0, 1.0)
    }
}

/// Fill ratio for the vertical bar. Mute always empties the bar.
pub fn fill_ratio(level: f64, muted: bool) -> f64 {
    if muted {
        0.0
    } else {
        clamp_level(level)
    }
}

/// Pixel/point height of the fill inside a track of `track_height`.
pub fn vertical_fill_height(level: f64, track_height: f64, muted: bool) -> f64 {
    track_height.max(0.0) * fill_ratio(level, muted)
}

pub fn level_hud_kind_for_binding(binding: &SliderBinding) -> Option<LevelHudKind> {
    match binding {
        SliderBinding::Volume => Some(LevelHudKind::Volume),
        SliderBinding::DisplayBrightness => Some(LevelHudKind::Brightness),
        _ => None,
    }
}

pub fn level_hud_kind_for_action(action: &PadAction) -> Option<LevelHudKind> {
    match action {
        PadAction::VolumeUp | PadAction::VolumeDown | PadAction::VolumeSet(_) | PadAction::Mute => {
            Some(LevelHudKind::Volume)
        }
        PadAction::BrightnessUp | PadAction::BrightnessDown | PadAction::BrightnessSet(_) => {
            Some(LevelHudKind::Brightness)
        }
        _ => None,
    }
}

pub fn level_hud_kind_for_actions(actions: &[PadAction]) -> Option<LevelHudKind> {
    actions.iter().rev().find_map(level_hud_kind_for_action)
}

/// The pill is never shown at process start or while idle.
pub fn level_hud_visible_at_launch() -> bool {
    false
}

/// Right-edge frame: inset from the right of `visible`, vertically centered,
/// and clamped so a small or offset (multi-monitor) screen still contains it.
pub fn right_edge_level_hud_frame(visible: PadRect) -> PadRect {
    right_edge_level_hud_frame_with_size(
        visible,
        LEVEL_HUD_WIDTH,
        LEVEL_HUD_HEIGHT,
        LEVEL_HUD_RIGHT_INSET,
    )
}

pub fn right_edge_level_hud_frame_with_size(
    visible: PadRect,
    width: f64,
    height: f64,
    inset: f64,
) -> PadRect {
    let vis_w = visible.width.max(0.0);
    let vis_h = visible.height.max(0.0);
    let width = width.max(0.0).min(vis_w);
    let height = height.max(0.0).min(vis_h);
    let max_inset = (vis_w - width).max(0.0);
    let inset = inset.max(0.0).min(max_inset);

    let mut x = visible.x + vis_w - inset - width;
    let mut y = visible.y + (vis_h - height) / 2.0;

    let min_x = visible.x;
    let max_x = visible.x + vis_w - width;
    let min_y = visible.y;
    let max_y = visible.y + vis_h - height;
    x = clamp_range(x, min_x, max_x.max(min_x));
    y = clamp_range(y, min_y, max_y.max(min_y));

    PadRect::new(x, y, width, height)
}

fn clamp_range(value: f64, min_value: f64, max_value: f64) -> f64 {
    value.max(min_value).min(max_value)
}

/// Generation counter so rapid slider events keep the HUD up and only the
/// latest hide timer is allowed to order the panel out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LevelHudHideTimer {
    generation: u64,
    visible: bool,
}

impl LevelHudHideTimer {
    pub fn hidden_at_launch() -> Self {
        Self {
            generation: 0,
            visible: false,
        }
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Record a new volume/brightness adjustment and return the token the
    /// hide timer for this adjustment must present.
    pub fn note_adjustment(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.visible = true;
        self.generation
    }

    /// Keep the pill on screen while a slider is still engaged, without
    /// treating a stale timer as current.
    pub fn note_engaged(&mut self) -> u64 {
        if !self.visible {
            return self.note_adjustment();
        }
        self.generation = self.generation.wrapping_add(1);
        self.generation
    }

    pub fn should_hide(&self, generation: u64) -> bool {
        self.visible && self.generation == generation
    }

    pub fn hide_if_current(&mut self, generation: u64) -> bool {
        if self.should_hide(generation) {
            self.visible = false;
            true
        } else {
            false
        }
    }

    pub fn hide_now(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.visible = false;
    }
}

/// Decide whether this engine/output moment should present the level HUD.
pub fn level_hud_should_present(
    engaged: Option<LevelHudKind>,
    actions: &[PadAction],
) -> Option<LevelHudKind> {
    engaged.or_else(|| level_hud_kind_for_actions(actions))
}

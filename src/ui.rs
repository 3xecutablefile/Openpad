use crate::binding::SliderBinding;
use crate::edge::{EdgeGestureSettings, EdgeHitTester, EdgeRegion};
use crate::geometry::{PadPoint, PadRect};

/// Shared OpenSuite config path shown in Settings.
pub const OPENSUITE_CONFIG_DISPLAY: &str = "~/.config/opensuite/config.json";

/// The three settings panes in the native OpenPad window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SettingsPane {
    #[default]
    Draw,
    Trackpad,
    Settings,
}

impl SettingsPane {
    pub const ALL: [SettingsPane; 3] = [Self::Draw, Self::Trackpad, Self::Settings];

    pub fn title(self) -> &'static str {
        match self {
            Self::Draw => "Draw",
            Self::Trackpad => "Trackpad",
            Self::Settings => "Settings",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Draw => "hand.draw",
            Self::Trackpad => "rectangle.and.hand.point.up.left",
            Self::Settings => "gearshape",
        }
    }

    pub fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or(Self::Draw)
    }

    pub fn index(self) -> usize {
        match self {
            Self::Draw => 0,
            Self::Trackpad => 1,
            Self::Settings => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PermissionPill {
    pub label: &'static str,
    pub granted: bool,
}

pub fn permission_pill(granted: bool) -> PermissionPill {
    if granted {
        PermissionPill {
            label: "Granted",
            granted: true,
        }
    } else {
        PermissionPill {
            label: "Needs Permission",
            granted: false,
        }
    }
}

pub fn pad_status_title(paused: bool, pad_active: bool) -> &'static str {
    if paused {
        "Paused"
    } else if pad_active {
        "Active"
    } else {
        "Idle"
    }
}

pub fn pad_status_detail(
    paused: bool,
    pad_active: bool,
    trigger_name: &str,
    trigger_mode: &str,
) -> String {
    if paused {
        "Paused. The trackpad behaves normally until you resume OpenPad.".into()
    } else if pad_active {
        format!("Active. The pointer stays put while you hold {trigger_name}.")
    } else if trigger_mode.eq_ignore_ascii_case("toggle") {
        format!("Idle. Press {trigger_name} to turn the pad on, then draw or slide.")
    } else {
        format!("Idle. Hold {trigger_name} to turn the trackpad into the control pad.")
    }
}

pub fn clutching_detail() -> &'static str {
    "Continuous clutching keeps a slider’s position when you lift and put your finger back down."
}

pub fn edge_slider_label(region: EdgeRegion) -> &'static str {
    match region {
        EdgeRegion::Left => "Display Brightness",
        EdgeRegion::Right => "Volume",
        EdgeRegion::Top => "Keyboard Brightness",
        EdgeRegion::Bottom => "Media Scrub",
        _ => "None",
    }
}

/// Landscape MacBook trackpad width:height.
pub const TRACKPAD_DIAGRAM_ASPECT: f64 = 1.55;

pub fn landscape_trackpad_frame(available_width: f64, available_height: f64) -> PadRect {
    let max_width = available_width.clamp(1.0, 400.0);
    let max_height = available_height.clamp(1.0, 260.0);
    let mut width = max_width.min(400.0);
    let mut height = width / TRACKPAD_DIAGRAM_ASPECT;
    if height > max_height {
        height = max_height;
        width = height * TRACKPAD_DIAGRAM_ASPECT;
    }
    if available_height >= 220.0
        && height < 220.0
        && available_width >= 220.0 * TRACKPAD_DIAGRAM_ASPECT
    {
        height = 220.0_f64.min(max_height);
        width = (height * TRACKPAD_DIAGRAM_ASPECT).min(max_width);
        height = width / TRACKPAD_DIAGRAM_ASPECT;
    }
    if available_width >= 340.0 && width < 340.0 && max_height * TRACKPAD_DIAGRAM_ASPECT >= 340.0 {
        width = 340.0_f64.min(max_width);
        height = width / TRACKPAD_DIAGRAM_ASPECT;
        if height > max_height {
            height = max_height;
            width = height * TRACKPAD_DIAGRAM_ASPECT;
        }
    }
    PadRect::new(0.0, 0.0, width.max(1.0), height.max(1.0))
}

pub fn diagram_region_label(region: EdgeRegion, settings: &EdgeGestureSettings) -> String {
    if region.is_corner() {
        return settings.corner_action(region).display_name();
    }
    match settings.edge_binding(region) {
        SliderBinding::DisplayBrightness => "Brightness".into(),
        SliderBinding::KeyboardBrightness => "Keyboard".into(),
        other => other.display_name().to_string(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepperControlLayout {
    pub edge_label_x: f64,
    pub edge_label_w: f64,
    pub edge_minus_x: f64,
    pub edge_plus_x: f64,
    pub sensitivity_label_x: f64,
    pub sensitivity_label_w: f64,
    pub sensitivity_minus_x: f64,
    pub sensitivity_plus_x: f64,
    pub button_w: f64,
    pub row_y: f64,
}

pub fn edge_stepper_layout(card_width: f64) -> StepperControlLayout {
    let button_w = 32.0;
    let gap = 8.0;
    let inset = 16.0;
    let usable = (card_width - inset * 2.0).max(240.0);
    let half = usable / 2.0;
    let edge_label_x = inset;
    let edge_minus_x = inset + half - button_w * 2.0 - gap;
    let edge_plus_x = edge_minus_x + button_w + 4.0;
    let edge_label_w = (edge_minus_x - edge_label_x - gap).max(72.0);
    let sensitivity_label_x = inset + half + gap;
    let sensitivity_plus_x = card_width - inset - button_w;
    let sensitivity_minus_x = sensitivity_plus_x - button_w - 4.0;
    let sensitivity_label_w = (sensitivity_minus_x - sensitivity_label_x - gap).max(88.0);
    StepperControlLayout {
        edge_label_x,
        edge_label_w,
        edge_minus_x,
        edge_plus_x,
        sensitivity_label_x,
        sensitivity_label_w,
        sensitivity_minus_x,
        sensitivity_plus_x,
        button_w,
        row_y: 48.0,
    }
}

pub fn stepper_controls_overlap(card_width: f64) -> bool {
    let layout = edge_stepper_layout(card_width);
    let edge_label_end = layout.edge_label_x + layout.edge_label_w;
    let sensitivity_label_end = layout.sensitivity_label_x + layout.sensitivity_label_w;
    edge_label_end > layout.edge_minus_x
        || layout.edge_plus_x + layout.button_w > layout.sensitivity_label_x
        || sensitivity_label_end > layout.sensitivity_minus_x
        || layout.sensitivity_plus_x + layout.button_w > card_width - 8.0
}

pub fn next_slider_binding(current: &SliderBinding) -> SliderBinding {
    const CHOICES: [SliderBinding; 11] = [
        SliderBinding::None,
        SliderBinding::Volume,
        SliderBinding::DisplayBrightness,
        SliderBinding::KeyboardBrightness,
        SliderBinding::Scroll,
        SliderBinding::Zoom,
        SliderBinding::SwitchApps,
        SliderBinding::SwitchTabs,
        SliderBinding::SwitchDesktops,
        SliderBinding::UndoRedo,
        SliderBinding::MediaScrub,
    ];
    let index = CHOICES
        .iter()
        .position(|choice| choice == current)
        .unwrap_or(CHOICES.len() - 1);
    CHOICES[(index + 1) % CHOICES.len()].clone()
}

/// Interactive settings diagram of a Mac trackpad, using the same hit tester as the engine.
#[derive(Clone, Debug)]
pub struct TrackpadDiagram {
    pub pad: PadRect,
    pub settings: EdgeGestureSettings,
}

impl TrackpadDiagram {
    pub fn new(pad: PadRect, settings: EdgeGestureSettings) -> Self {
        Self {
            pad,
            settings: settings.clamped(),
        }
    }

    pub fn pad_to_view(&self, point: PadPoint) -> (f64, f64) {
        (
            self.pad.x + point.x * self.pad.width,
            self.pad.y + point.y * self.pad.height,
        )
    }

    pub fn view_to_pad(&self, x: f64, y: f64) -> Option<PadPoint> {
        if self.pad.width <= 0.0 || self.pad.height <= 0.0 {
            return None;
        }
        let nx = (x - self.pad.x) / self.pad.width;
        let ny = (y - self.pad.y) / self.pad.height;
        if !(0.0..=1.0).contains(&nx) || !(0.0..=1.0).contains(&ny) {
            return None;
        }
        Some(PadPoint::new(nx, ny))
    }

    pub fn region_at_view_point(&self, x: f64, y: f64) -> EdgeRegion {
        match self.view_to_pad(x, y) {
            Some(point) => EdgeHitTester::region(point, &self.settings),
            None => EdgeRegion::None,
        }
    }

    pub fn region_rect(&self, region: EdgeRegion) -> PadRect {
        let edge = self.settings.edge_width;
        let corner = self.settings.corner_size;
        let (x, y, w, h) = match region {
            EdgeRegion::Left => (0.0, corner, edge, (1.0 - 2.0 * corner).max(0.0)),
            EdgeRegion::Right => (1.0 - edge, corner, edge, (1.0 - 2.0 * corner).max(0.0)),
            EdgeRegion::Top => (corner, 1.0 - edge, (1.0 - 2.0 * corner).max(0.0), edge),
            EdgeRegion::Bottom => (corner, 0.0, (1.0 - 2.0 * corner).max(0.0), edge),
            EdgeRegion::TopLeft => (0.0, 1.0 - corner, corner, corner),
            EdgeRegion::TopRight => (1.0 - corner, 1.0 - corner, corner, corner),
            EdgeRegion::BottomLeft => (0.0, 0.0, corner, corner),
            EdgeRegion::BottomRight => (1.0 - corner, 0.0, corner, corner),
            EdgeRegion::None => (0.0, 0.0, 0.0, 0.0),
        };
        PadRect::new(
            self.pad.x + x * self.pad.width,
            self.pad.y + y * self.pad.height,
            w * self.pad.width,
            h * self.pad.height,
        )
    }
}

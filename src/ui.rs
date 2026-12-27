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

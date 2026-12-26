use serde::{Deserialize, Serialize};

use crate::geometry::{GeometryMath, PadPoint};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PadZone {
    LeftEdge,
    RightEdge,
    BottomEdge,
    TopButtons,
    MiddleDraw,
    #[default]
    None,
}

impl PadZone {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::LeftEdge => "Left Edge",
            Self::RightEdge => "Right Edge",
            Self::BottomEdge => "Bottom Edge",
            Self::TopButtons => "Top Buttons",
            Self::MiddleDraw => "Draw Pad",
            Self::None => "None",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoneMetrics {
    pub edge_width: f64,
    pub top_height: f64,
    pub bottom_height: f64,
}

impl Default for ZoneMetrics {
    fn default() -> Self {
        Self {
            edge_width: 0.12,
            top_height: 0.18,
            bottom_height: 0.12,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoneEnablement {
    pub left_edge: bool,
    pub right_edge: bool,
    pub bottom_edge: bool,
    pub top_buttons: bool,
    pub middle_draw: bool,
}

impl Default for ZoneEnablement {
    fn default() -> Self {
        Self {
            left_edge: true,
            right_edge: true,
            bottom_edge: false,
            top_buttons: true,
            middle_draw: true,
        }
    }
}

impl ZoneEnablement {
    pub fn is_enabled(self, zone: PadZone) -> bool {
        match zone {
            PadZone::LeftEdge => self.left_edge,
            PadZone::RightEdge => self.right_edge,
            PadZone::BottomEdge => self.bottom_edge,
            PadZone::TopButtons => self.top_buttons,
            PadZone::MiddleDraw => self.middle_draw,
            PadZone::None => false,
        }
    }
}

pub struct ZoneHitTester;

impl ZoneHitTester {
    pub const DEFAULT_HYSTERESIS: f64 = 0.028;

    /// Classify a normalized point. Top and bottom bars win over the side edges
    /// so the corners belong to the horizontal strips.
    pub fn zone(
        point: PadPoint,
        metrics: ZoneMetrics,
        enabled: ZoneEnablement,
        previous: PadZone,
        hysteresis: f64,
    ) -> PadZone {
        let raw = Self::classify(point, metrics, enabled);
        if hysteresis <= 0.0 || previous == PadZone::None || previous == raw {
            return raw;
        }
        if Self::contains(point, previous, metrics, enabled, hysteresis) {
            return previous;
        }
        raw
    }

    fn classify(point: PadPoint, metrics: ZoneMetrics, enabled: ZoneEnablement) -> PadZone {
        let x = GeometryMath::clamp(point.x);
        let y = GeometryMath::clamp(point.y);

        if y >= 1.0 - metrics.top_height {
            return if enabled.top_buttons {
                PadZone::TopButtons
            } else {
                PadZone::None
            };
        }
        if y <= metrics.bottom_height {
            if enabled.bottom_edge {
                return PadZone::BottomEdge;
            }
            if x <= metrics.edge_width || x >= 1.0 - metrics.edge_width {
                return PadZone::None;
            }
            return if enabled.middle_draw {
                PadZone::MiddleDraw
            } else {
                PadZone::None
            };
        }
        if x <= metrics.edge_width {
            return if enabled.left_edge {
                PadZone::LeftEdge
            } else {
                PadZone::None
            };
        }
        if x >= 1.0 - metrics.edge_width {
            return if enabled.right_edge {
                PadZone::RightEdge
            } else {
                PadZone::None
            };
        }
        if enabled.middle_draw {
            PadZone::MiddleDraw
        } else {
            PadZone::None
        }
    }

    fn contains(
        point: PadPoint,
        zone: PadZone,
        metrics: ZoneMetrics,
        enabled: ZoneEnablement,
        expansion: f64,
    ) -> bool {
        if !enabled.is_enabled(zone) {
            return false;
        }
        let x = GeometryMath::clamp(point.x);
        let y = GeometryMath::clamp(point.y);
        let edge = metrics.edge_width + expansion;
        let top = metrics.top_height + expansion;
        let bottom = metrics.bottom_height + expansion;

        match zone {
            PadZone::TopButtons => y >= 1.0 - top,
            PadZone::BottomEdge => y <= bottom,
            PadZone::LeftEdge => {
                x <= edge
                    && y < 1.0 - metrics.top_height + expansion
                    && y > metrics.bottom_height - expansion
            }
            PadZone::RightEdge => {
                x >= 1.0 - edge
                    && y < 1.0 - metrics.top_height + expansion
                    && y > metrics.bottom_height - expansion
            }
            PadZone::MiddleDraw => {
                let in_top = y >= 1.0 - metrics.top_height + expansion;
                let in_bottom = enabled.bottom_edge && y <= metrics.bottom_height - expansion;
                let in_left = x <= metrics.edge_width - expansion;
                let in_right = x >= 1.0 - metrics.edge_width + expansion;
                !in_top && !in_bottom && !in_left && !in_right
            }
            PadZone::None => false,
        }
    }
}

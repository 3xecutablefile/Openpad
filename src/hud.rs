use crate::geometry::PadPoint;
use crate::layout::{HUDMode, PadLayout};
use crate::zone::PadZone;

#[derive(Clone, Debug, PartialEq)]
pub struct HUDState {
    pub is_visible: bool,
    pub mode: HUDMode,
    pub title: String,
    pub subtitle: String,
    pub slider_level: Option<f64>,
    pub hovered_button: Option<String>,
    pub stroke: Vec<PadPoint>,
    pub matched_shape: Option<String>,
    pub finger: Option<PadPoint>,
    pub active_zone: PadZone,
    pub layout: Option<PadLayout>,
    pub hovered_action: Option<String>,
    pub hovered_symbol: Option<String>,
    pub hovered_button_index: Option<usize>,
    pub confirmation_flash: bool,
}

impl Default for HUDState {
    fn default() -> Self {
        Self::hidden()
    }
}

impl HUDState {
    pub fn hidden() -> Self {
        Self {
            is_visible: false,
            mode: HUDMode::Minimal,
            title: String::new(),
            subtitle: String::new(),
            slider_level: None,
            hovered_button: None,
            stroke: Vec::new(),
            matched_shape: None,
            finger: None,
            active_zone: PadZone::None,
            layout: None,
            hovered_action: None,
            hovered_symbol: None,
            hovered_button_index: None,
            confirmation_flash: false,
        }
    }
}

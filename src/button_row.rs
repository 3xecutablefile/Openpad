use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

use crate::action::PadAction;
use crate::geometry::GeometryMath;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PadButton {
    pub id: Uuid,
    pub label: String,
    pub action: PadAction,
    pub relative_width: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tint_hex: Option<String>,
    pub is_enabled: bool,
}

impl PadButton {
    pub fn new(label: impl Into<String>, action: PadAction) -> Self {
        Self {
            id: Uuid::new_v4(),
            label: label.into(),
            action,
            relative_width: 1.0,
            symbol_name: None,
            tint_hex: None,
            is_enabled: true,
        }
    }

    pub fn with_symbol(mut self, symbol: impl Into<String>) -> Self {
        self.symbol_name = Some(symbol.into());
        self
    }

    pub fn with_width(mut self, width: f64) -> Self {
        self.relative_width = width.max(0.05);
        self
    }
}

impl<'de> Deserialize<'de> for PadButton {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Raw {
            id: Uuid,
            label: String,
            action: PadAction,
            relative_width: Option<f64>,
            symbol_name: Option<String>,
            tint_hex: Option<String>,
            is_enabled: Option<bool>,
        }
        let raw = Raw::deserialize(deserializer)?;
        Ok(Self {
            id: raw.id,
            label: raw.label,
            action: raw.action,
            relative_width: raw.relative_width.unwrap_or(1.0).max(0.05),
            symbol_name: raw.symbol_name,
            tint_hex: raw.tint_hex,
            is_enabled: raw.is_enabled.unwrap_or(true),
        })
    }
}

pub struct ButtonRow;

impl ButtonRow {
    pub const MAXIMUM_BUTTONS: usize = 8;
    pub const SINGLE_BUTTON_VISUAL_WIDTH: f64 = 0.36;
    pub const DEFAULT_HYSTERESIS: f64 = 0.018;

    pub fn normalized_widths(buttons: &[PadButton]) -> Vec<f64> {
        if buttons.is_empty() {
            return Vec::new();
        }
        if buttons.len() <= 3 {
            let total: f64 = buttons.iter().map(|button| button.relative_width).sum();
            if total <= 0.0 {
                return vec![1.0 / buttons.len() as f64; buttons.len()];
            }
            return buttons
                .iter()
                .map(|button| button.relative_width / total)
                .collect();
        }
        vec![1.0 / buttons.len() as f64; buttons.len()]
    }

    /// Visual slots along the top bar. A single button is centered at a
    /// comfortable width; two or more buttons fill the bar using hit-test widths.
    pub fn visual_slots(buttons: &[PadButton]) -> Vec<(f64, f64)> {
        if buttons.is_empty() {
            return Vec::new();
        }
        if buttons.len() == 1 {
            let width = Self::SINGLE_BUTTON_VISUAL_WIDTH;
            return vec![((1.0 - width) / 2.0, width)];
        }
        let widths = Self::normalized_widths(buttons);
        let mut start = 0.0;
        widths
            .into_iter()
            .map(|width| {
                let slot = (start, width);
                start += width;
                slot
            })
            .collect()
    }

    pub fn button_index(
        x: f64,
        buttons: &[PadButton],
        previous: Option<usize>,
        hysteresis: f64,
    ) -> Option<usize> {
        if buttons.is_empty() {
            return None;
        }
        let raw = Self::classify(x, buttons);
        let Some(previous) = previous else {
            return raw;
        };
        if hysteresis <= 0.0 || previous >= buttons.len() || Some(previous) == raw {
            return raw;
        }
        let clamped = GeometryMath::clamp(x);
        let widths = Self::normalized_widths(buttons);
        let mut start = 0.0;
        for width in widths.iter().take(previous) {
            start += *width;
        }
        let end = start + widths[previous];
        if clamped >= start - hysteresis && clamped <= end + hysteresis {
            return Some(previous);
        }
        raw
    }

    fn classify(x: f64, buttons: &[PadButton]) -> Option<usize> {
        if buttons.is_empty() {
            return None;
        }
        let clamped = GeometryMath::clamp(x);
        let widths = Self::normalized_widths(buttons);
        let mut cursor = 0.0;
        for (index, width) in widths.iter().enumerate() {
            let next = cursor + width;
            if clamped >= cursor && (clamped < next || index == widths.len() - 1) {
                return Some(index);
            }
            cursor = next;
        }
        Some(widths.len() - 1)
    }

    pub fn button(x: f64, buttons: &[PadButton]) -> Option<&PadButton> {
        Self::button_index(x, buttons, None, 0.0).map(|index| &buttons[index])
    }
}

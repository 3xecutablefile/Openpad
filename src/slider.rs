use serde::{Deserialize, Serialize};

use crate::geometry::GeometryMath;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SliderConfiguration {
    pub step_size: f64,
    pub invert: bool,
}

impl Default for SliderConfiguration {
    fn default() -> Self {
        Self {
            step_size: 0.04,
            invert: false,
        }
    }
}

impl SliderConfiguration {
    pub fn new(step_size: f64, invert: bool) -> Self {
        Self {
            step_size: step_size.max(0.005),
            invert,
        }
    }

    pub fn sensitivity(&self) -> f64 {
        (0.04 / self.step_size.max(0.005)).clamp(0.25, 4.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderUpdate {
    pub steps: i32,
    pub level: f64,
    pub did_tick: bool,
}

/// Quantizes continuous finger travel along an edge into discrete steps.
#[derive(Clone, Debug)]
pub struct SliderEngine {
    pub configuration: SliderConfiguration,
    last_quantized: Option<f64>,
    origin: Option<f64>,
}

impl Default for SliderEngine {
    fn default() -> Self {
        Self::new(SliderConfiguration::default())
    }
}

impl SliderEngine {
    pub fn new(configuration: SliderConfiguration) -> Self {
        Self {
            configuration,
            last_quantized: None,
            origin: None,
        }
    }

    pub fn begin(&mut self, position: f64) {
        let raw = if self.configuration.invert {
            1.0 - position
        } else {
            position
        };
        self.origin = Some(raw);
        self.last_quantized = Some(self.quantized(raw));
    }

    pub fn update(&mut self, position: f64) -> SliderUpdate {
        let raw = if self.configuration.invert {
            1.0 - position
        } else {
            position
        };
        let current = self.quantized(raw);
        let Some(previous) = self.last_quantized else {
            self.begin(position);
            return SliderUpdate {
                steps: 0,
                level: GeometryMath::clamp(raw),
                did_tick: false,
            };
        };
        let delta_steps = ((current - previous) / self.configuration.step_size).round() as i32;
        if delta_steps != 0 {
            self.last_quantized = Some(current);
        }
        SliderUpdate {
            steps: delta_steps,
            level: GeometryMath::clamp(raw),
            did_tick: delta_steps != 0,
        }
    }

    pub fn end(&mut self) {
        self.last_quantized = None;
        self.origin = None;
    }

    pub fn is_active(&self) -> bool {
        self.last_quantized.is_some()
    }

    fn quantized(&self, position: f64) -> f64 {
        let clamped = GeometryMath::clamp(position);
        let steps = (clamped / self.configuration.step_size).round();
        steps * self.configuration.step_size
    }
}

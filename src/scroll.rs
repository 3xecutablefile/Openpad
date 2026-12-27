use crate::action::PadAction;

/// Unbounded relative scroll with joystick-style edge-hold auto-scroll.
#[derive(Clone, Debug)]
pub struct ScrollEngine {
    invert: bool,
    sensitivity: f64,
    vertical: bool,
    last_axis: Option<f64>,
    last_timestamp: Option<f64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollTick {
    pub dx: f64,
    pub dy: f64,
}

impl ScrollTick {
    pub fn is_zero(self) -> bool {
        self.dx == 0.0 && self.dy == 0.0
    }

    pub fn action(self) -> Option<PadAction> {
        if self.is_zero() {
            None
        } else {
            Some(PadAction::Scroll {
                dx: self.dx,
                dy: self.dy,
            })
        }
    }
}

impl ScrollEngine {
    pub const PIXELS_PER_UNIT: f64 = 960.0;
    pub const HOLD_PIXELS_PER_SECOND: f64 = 840.0;
    pub const END_ZONE: f64 = 0.15;
    pub const DEADZONE: f64 = 0.18;
    pub const MAX_DT: f64 = 0.05;

    pub fn new(invert: bool, sensitivity: f64, vertical: bool) -> Self {
        Self {
            invert,
            sensitivity: sensitivity.clamp(0.25, 4.0),
            vertical,
            last_axis: None,
            last_timestamp: None,
        }
    }

    pub fn begin(&mut self, axis: f64, timestamp: f64) {
        self.last_axis = Some(axis);
        self.last_timestamp = Some(timestamp);
    }

    pub fn update(&mut self, axis: f64, timestamp: f64) -> ScrollTick {
        let Some(previous_axis) = self.last_axis else {
            self.begin(axis, timestamp);
            return ScrollTick::default();
        };
        let dt = match self.last_timestamp {
            Some(previous) if timestamp > previous => (timestamp - previous).min(Self::MAX_DT),
            _ => 0.0,
        };
        let mut delta = axis - previous_axis;
        if self.invert {
            delta = -delta;
        }
        let relative = delta * Self::PIXELS_PER_UNIT * self.sensitivity;
        let mut hold =
            Self::hold_amount(axis) * Self::HOLD_PIXELS_PER_SECOND * self.sensitivity * dt;
        if self.invert {
            hold = -hold;
        }
        self.last_axis = Some(axis);
        self.last_timestamp = Some(timestamp);
        let pixels = relative + hold;
        if self.vertical {
            ScrollTick {
                dx: 0.0,
                dy: pixels,
            }
        } else {
            ScrollTick {
                dx: pixels,
                dy: 0.0,
            }
        }
    }

    pub fn end(&mut self) {
        self.last_axis = None;
        self.last_timestamp = None;
    }

    pub fn is_active(&self) -> bool {
        self.last_axis.is_some()
    }

    /// Rate-scroll when the finger is away from center, strongest in the end zones.
    pub fn hold_amount(axis: f64) -> f64 {
        let axis = axis.clamp(0.0, 1.0);
        if axis >= 1.0 - Self::END_ZONE {
            ((axis - (1.0 - Self::END_ZONE)) / Self::END_ZONE).clamp(0.0, 1.0)
        } else if axis <= Self::END_ZONE {
            -((Self::END_ZONE - axis) / Self::END_ZONE).clamp(0.0, 1.0)
        } else {
            let offset = axis - 0.5;
            if offset.abs() <= Self::DEADZONE {
                0.0
            } else {
                let depth =
                    ((offset.abs() - Self::DEADZONE) / (0.5 - Self::DEADZONE)).clamp(0.0, 1.0);
                offset.signum() * depth
            }
        }
    }
}

impl Default for ScrollEngine {
    fn default() -> Self {
        Self::new(false, 1.0, true)
    }
}

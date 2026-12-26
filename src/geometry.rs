use serde::{Deserialize, Serialize};

/// A point in normalized trackpad space: x grows to the right, y grows toward the top.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PadPoint {
    pub x: f64,
    pub y: f64,
}

impl PadPoint {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn distance(self, other: PadPoint) -> f64 {
        let dx = other.x - self.x;
        let dy = other.y - self.y;
        (dx * dx + dy * dy).sqrt()
    }

    pub fn applying(self, dx: f64, dy: f64) -> PadPoint {
        PadPoint {
            x: GeometryMath::clamp(self.x + dx),
            y: GeometryMath::clamp(self.y + dy),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PadRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl PadRect {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn min_x(self) -> f64 {
        self.x
    }
    pub fn max_x(self) -> f64 {
        self.x + self.width
    }
    pub fn min_y(self) -> f64 {
        self.y
    }
    pub fn max_y(self) -> f64 {
        self.y + self.height
    }

    pub fn contains(self, point: PadPoint) -> bool {
        point.x >= self.min_x()
            && point.x <= self.max_x()
            && point.y >= self.min_y()
            && point.y <= self.max_y()
    }
}

pub struct GeometryMath;

impl GeometryMath {
    pub fn clamp(value: f64) -> f64 {
        Self::clamp_range(value, 0.0, 1.0)
    }

    pub fn clamp_range(value: f64, min_value: f64, max_value: f64) -> f64 {
        value.max(min_value).min(max_value)
    }

    pub fn path_length(points: &[PadPoint]) -> f64 {
        if points.len() < 2 {
            return 0.0;
        }
        let mut length = 0.0;
        for index in 1..points.len() {
            length += points[index - 1].distance(points[index]);
        }
        length
    }
}

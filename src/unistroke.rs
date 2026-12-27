use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::geometry::{GeometryMath, PadPoint};

/// Pure implementation of the $1 Unistroke Recognizer
/// (Wobbrock, Wilson & Li, UIST 2007).
#[derive(Clone, Debug, Default)]
pub struct UnistrokeRecognizer {
    pub templates: Vec<UnistrokeTemplate>,
}

impl UnistrokeRecognizer {
    pub const SAMPLE_COUNT: usize = 64;
    pub const SQUARE_SIZE: f64 = 250.0;
    pub const ANGLE_RANGE: f64 = 45.0 * std::f64::consts::PI / 180.0;
    pub const ANGLE_PRECISION: f64 = 2.0 * std::f64::consts::PI / 180.0;

    pub fn half_diagonal() -> f64 {
        0.5 * (Self::SQUARE_SIZE * Self::SQUARE_SIZE + Self::SQUARE_SIZE * Self::SQUARE_SIZE).sqrt()
    }

    pub fn new(templates: Vec<UnistrokeTemplate>) -> Self {
        Self { templates }
    }

    pub fn add_template(&mut self, template: UnistrokeTemplate) {
        self.templates.push(template);
    }

    pub fn recognize(&self, points: &[PadPoint]) -> Option<RecognitionResult> {
        if points.len() < 2 || GeometryMath::path_length(points) <= 0.02 {
            return None;
        }
        let candidate_rotation = UnistrokeTemplate::normalized(points, true).0;
        let candidate_oriented = UnistrokeTemplate::normalized(points, false).0;

        let mut best: Option<RecognitionResult> = None;
        for template in &self.templates {
            let candidate = if template.rotation_invariant {
                &candidate_rotation
            } else {
                &candidate_oriented
            };
            let distance = if template.rotation_invariant {
                Self::distance_at_best_angle(
                    candidate,
                    template,
                    -Self::ANGLE_RANGE,
                    Self::ANGLE_RANGE,
                    Self::ANGLE_PRECISION,
                )
            } else {
                Self::path_distance(candidate, &template.points)
            };
            let score = (1.0 - distance / Self::half_diagonal()).max(0.0);
            if best
                .as_ref()
                .map(|current| score > current.score)
                .unwrap_or(true)
            {
                best = Some(RecognitionResult {
                    name: template.name.clone(),
                    score,
                    template_id: template.id,
                });
            }
        }
        best
    }

    pub fn similarity(&self, a: &[PadPoint], b: &[PadPoint], rotation_invariant: bool) -> f64 {
        let left = UnistrokeTemplate::normalized(a, rotation_invariant).0;
        let right = UnistrokeTemplate::new("rhs", b.to_vec(), rotation_invariant);
        let distance = if rotation_invariant {
            Self::distance_at_best_angle(
                &left,
                &right,
                -Self::ANGLE_RANGE,
                Self::ANGLE_RANGE,
                Self::ANGLE_PRECISION,
            )
        } else {
            Self::path_distance(&left, &right.points)
        };
        (1.0 - distance / Self::half_diagonal()).max(0.0)
    }

    pub fn resample(points: &[PadPoint], count: usize) -> Vec<PadPoint> {
        let Some(first) = points.first().copied() else {
            return Vec::new();
        };
        let interval = GeometryMath::path_length(points) / (count as f64 - 1.0);
        if interval <= 0.0 {
            return vec![first; count];
        }

        let mut source = points.to_vec();
        let mut resampled = vec![first];
        let mut accumulated = 0.0;
        let mut index = 1;
        while index < source.len() {
            let previous = source[index - 1];
            let current = source[index];
            let segment = previous.distance(current);
            if accumulated + segment >= interval && segment > 0.0 {
                let t = (interval - accumulated) / segment;
                let interpolated = PadPoint::new(
                    previous.x + t * (current.x - previous.x),
                    previous.y + t * (current.y - previous.y),
                );
                resampled.push(interpolated);
                source.insert(index, interpolated);
                accumulated = 0.0;
            } else {
                accumulated += segment;
            }
            index += 1;
        }
        if resampled.len() == count - 1 {
            if let Some(last) = source.last().copied() {
                resampled.push(last);
            }
        }
        while resampled.len() < count {
            if let Some(last) = resampled.last().copied() {
                resampled.push(last);
            } else {
                break;
            }
        }
        if resampled.len() > count {
            resampled.truncate(count);
        }
        resampled
    }

    pub fn centroid(points: &[PadPoint]) -> PadPoint {
        if points.is_empty() {
            return PadPoint::new(0.0, 0.0);
        }
        let mut sum_x = 0.0;
        let mut sum_y = 0.0;
        for point in points {
            sum_x += point.x;
            sum_y += point.y;
        }
        PadPoint::new(sum_x / points.len() as f64, sum_y / points.len() as f64)
    }

    pub fn indicative_angle(points: &[PadPoint]) -> f64 {
        let center = Self::centroid(points);
        let Some(first) = points.first() else {
            return 0.0;
        };
        (center.y - first.y).atan2(center.x - first.x)
    }

    pub fn rotate(points: &[PadPoint], radians: f64) -> Vec<PadPoint> {
        let center = Self::centroid(points);
        let cosine = radians.cos();
        let sine = radians.sin();
        points
            .iter()
            .map(|point| {
                let dx = point.x - center.x;
                let dy = point.y - center.y;
                PadPoint::new(
                    dx * cosine - dy * sine + center.x,
                    dx * sine + dy * cosine + center.y,
                )
            })
            .collect()
    }

    pub fn scale(points: &[PadPoint], size: f64) -> Vec<PadPoint> {
        let Some(first) = points.first() else {
            return Vec::new();
        };
        let mut min_x = first.x;
        let mut max_x = first.x;
        let mut min_y = first.y;
        let mut max_y = first.y;
        for point in points {
            min_x = min_x.min(point.x);
            max_x = max_x.max(point.x);
            min_y = min_y.min(point.y);
            max_y = max_y.max(point.y);
        }
        let width = max_x - min_x;
        let height = max_y - min_y;
        let longest = width.max(height);
        points
            .iter()
            .map(|point| {
                let sx = if width < 0.000_001 {
                    if longest < 0.000_001 {
                        1.0
                    } else {
                        size / longest
                    }
                } else {
                    size / width
                };
                let sy = if height < 0.000_001 {
                    if longest < 0.000_001 {
                        1.0
                    } else {
                        size / longest
                    }
                } else {
                    size / height
                };
                PadPoint::new(point.x * sx, point.y * sy)
            })
            .collect()
    }

    pub fn translate(points: &[PadPoint], origin: PadPoint) -> Vec<PadPoint> {
        let center = Self::centroid(points);
        points
            .iter()
            .map(|point| {
                PadPoint::new(point.x + origin.x - center.x, point.y + origin.y - center.y)
            })
            .collect()
    }

    pub fn path_distance(a: &[PadPoint], b: &[PadPoint]) -> f64 {
        let count = a.len().min(b.len());
        if count == 0 {
            return f64::INFINITY;
        }
        let mut total = 0.0;
        for index in 0..count {
            total += a[index].distance(b[index]);
        }
        total / count as f64
    }

    fn distance_at_angle(points: &[PadPoint], template: &UnistrokeTemplate, radians: f64) -> f64 {
        Self::path_distance(&Self::rotate(points, radians), &template.points)
    }

    fn distance_at_best_angle(
        points: &[PadPoint],
        template: &UnistrokeTemplate,
        start: f64,
        end: f64,
        precision: f64,
    ) -> f64 {
        let phi = 0.5 * (-1.0 + 5.0_f64.sqrt());
        let mut a = start;
        let mut b = end;
        let mut x1 = phi * a + (1.0 - phi) * b;
        let mut f1 = Self::distance_at_angle(points, template, x1);
        let mut x2 = (1.0 - phi) * a + phi * b;
        let mut f2 = Self::distance_at_angle(points, template, x2);
        while (b - a).abs() > precision {
            if f1 < f2 {
                b = x2;
                x2 = x1;
                f2 = f1;
                x1 = phi * a + (1.0 - phi) * b;
                f1 = Self::distance_at_angle(points, template, x1);
            } else {
                a = x1;
                x1 = x2;
                f1 = f2;
                x2 = (1.0 - phi) * a + phi * b;
                f2 = Self::distance_at_angle(points, template, x2);
            }
        }
        f1.min(f2)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnistrokeTemplate {
    pub id: Uuid,
    pub name: String,
    pub raw_points: Vec<PadPoint>,
    pub points: Vec<PadPoint>,
    pub rotation_invariant: bool,
}

impl UnistrokeTemplate {
    pub fn new(
        name: impl Into<String>,
        raw_points: Vec<PadPoint>,
        rotation_invariant: bool,
    ) -> Self {
        let points = Self::normalized(&raw_points, rotation_invariant).0;
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            raw_points,
            points,
            rotation_invariant,
        }
    }

    pub fn normalized(raw: &[PadPoint], rotation_invariant: bool) -> (Vec<PadPoint>, f64) {
        let mut points = UnistrokeRecognizer::resample(raw, UnistrokeRecognizer::SAMPLE_COUNT);
        let angle = UnistrokeRecognizer::indicative_angle(&points);
        if rotation_invariant {
            points = UnistrokeRecognizer::rotate(&points, -angle);
        }
        points = UnistrokeRecognizer::scale(&points, UnistrokeRecognizer::SQUARE_SIZE);
        points = UnistrokeRecognizer::translate(&points, PadPoint::new(0.0, 0.0));
        (points, angle)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecognitionResult {
    pub name: String,
    pub score: f64,
    pub template_id: Uuid,
}

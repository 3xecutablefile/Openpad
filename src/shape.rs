use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::action::PadAction;
use crate::geometry::{GeometryMath, PadPoint};
use crate::unistroke::{UnistrokeRecognizer, UnistrokeTemplate};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeDefinition {
    pub id: Uuid,
    pub name: String,
    pub action: PadAction,
    pub templates: Vec<UnistrokeTemplate>,
    pub is_built_in: bool,
    pub rotation_invariant: bool,
}

impl ShapeDefinition {
    pub fn new(
        name: impl Into<String>,
        action: PadAction,
        templates: Vec<UnistrokeTemplate>,
        is_built_in: bool,
        rotation_invariant: bool,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            action,
            templates,
            is_built_in,
            rotation_invariant,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShapeMatch {
    pub shape: ShapeDefinition,
    pub score: f64,
}

pub struct ShapeLibrary;

impl ShapeLibrary {
    pub const DEFAULT_THRESHOLD: f64 = 0.86;
    pub const SIMILARITY_WARNING_THRESHOLD: f64 = 0.80;

    pub fn built_in_shapes() -> Vec<ShapeDefinition> {
        vec![
            ShapeDefinition::new(
                "Circle",
                PadAction::MissionControl,
                vec![UnistrokeTemplate::new(
                    "Circle",
                    Self::circle_points(48),
                    true,
                )],
                true,
                true,
            ),
            ShapeDefinition::new(
                "Checkmark",
                PadAction::OpenApplication {
                    bundle_identifier: "com.apple.Notes".into(),
                    name: "Notes".into(),
                },
                vec![UnistrokeTemplate::new(
                    "Checkmark",
                    Self::checkmark_points(),
                    true,
                )],
                true,
                true,
            ),
            ShapeDefinition::new(
                "Z",
                PadAction::Undo,
                vec![UnistrokeTemplate::new("Z", Self::z_points(), true)],
                true,
                true,
            ),
            ShapeDefinition::new(
                "Swipe Up",
                PadAction::NewTab,
                vec![UnistrokeTemplate::new(
                    "Swipe Up",
                    Self::swipe_up_points(),
                    false,
                )],
                true,
                false,
            ),
        ]
    }

    pub fn recognizer(shapes: &[ShapeDefinition]) -> UnistrokeRecognizer {
        UnistrokeRecognizer::new(
            shapes
                .iter()
                .flat_map(|shape| shape.templates.clone())
                .collect(),
        )
    }

    pub fn match_stroke(
        stroke: &[PadPoint],
        shapes: &[ShapeDefinition],
        threshold: f64,
    ) -> Option<ShapeMatch> {
        let recognizer = Self::recognizer(shapes);
        let result = recognizer.recognize(stroke)?;
        if result.score < threshold {
            return None;
        }
        let shape = shapes.iter().find(|definition| {
            definition
                .templates
                .iter()
                .any(|template| template.id == result.template_id)
                || definition.name == result.name
        })?;
        Some(ShapeMatch {
            shape: shape.clone(),
            score: result.score,
        })
    }

    pub fn closest_existing_shape(
        samples: &[Vec<PadPoint>],
        shapes: &[ShapeDefinition],
    ) -> Option<(ShapeDefinition, f64)> {
        let recognizer = UnistrokeRecognizer::default();
        let mut best: Option<(ShapeDefinition, f64)> = None;
        for sample in samples {
            for shape in shapes {
                for template in &shape.templates {
                    let score = recognizer.similarity(
                        sample,
                        &template.raw_points,
                        shape.rotation_invariant,
                    );
                    if best
                        .as_ref()
                        .map(|current| score > current.1)
                        .unwrap_or(true)
                    {
                        best = Some((shape.clone(), score));
                    }
                }
            }
        }
        best
    }

    pub fn circle_points(samples: usize) -> Vec<PadPoint> {
        (0..=samples)
            .map(|index| {
                let t = index as f64 / samples as f64 * 2.0 * std::f64::consts::PI;
                PadPoint::new(0.5 + 0.26 * t.cos(), 0.5 + 0.26 * t.sin())
            })
            .collect()
    }

    pub fn checkmark_points() -> Vec<PadPoint> {
        Self::interpolate(
            &[
                PadPoint::new(0.22, 0.48),
                PadPoint::new(0.40, 0.22),
                PadPoint::new(0.78, 0.78),
            ],
            16,
        )
    }

    pub fn z_points() -> Vec<PadPoint> {
        Self::interpolate(
            &[
                PadPoint::new(0.22, 0.78),
                PadPoint::new(0.78, 0.78),
                PadPoint::new(0.22, 0.22),
                PadPoint::new(0.78, 0.22),
            ],
            14,
        )
    }

    pub fn swipe_up_points() -> Vec<PadPoint> {
        (0..=20)
            .map(|index| {
                let t = index as f64 / 20.0;
                PadPoint::new(0.50, 0.18 + 0.64 * t)
            })
            .collect()
    }

    pub fn interpolate(vertices: &[PadPoint], steps_per_segment: usize) -> Vec<PadPoint> {
        if vertices.len() < 2 {
            return vertices.to_vec();
        }
        let mut points = Vec::new();
        for index in 1..vertices.len() {
            let start = vertices[index - 1];
            let end = vertices[index];
            for step in 0..steps_per_segment {
                let t = step as f64 / steps_per_segment as f64;
                points.push(PadPoint::new(
                    start.x + t * (end.x - start.x),
                    start.y + t * (end.y - start.y),
                ));
            }
        }
        if let Some(last) = vertices.last().copied() {
            points.push(last);
        }
        points
    }
}

#[derive(Clone, Debug)]
pub struct ShapeTrainer {
    pub required_samples: usize,
    pub samples: Vec<Vec<PadPoint>>,
}

impl Default for ShapeTrainer {
    fn default() -> Self {
        Self {
            required_samples: 3,
            samples: Vec::new(),
        }
    }
}

impl ShapeTrainer {
    pub fn is_complete(&self) -> bool {
        self.samples.len() >= self.required_samples
    }

    pub fn reset(&mut self) {
        self.samples.clear();
    }

    pub fn add_sample(&mut self, points: Vec<PadPoint>) -> bool {
        if points.len() < 2 || GeometryMath::path_length(&points) <= 0.05 {
            return false;
        }
        self.samples.push(points);
        true
    }

    pub fn similarity_warning(&self, shapes: &[ShapeDefinition]) -> Option<(ShapeDefinition, f64)> {
        let closest = ShapeLibrary::closest_existing_shape(&self.samples, shapes)?;
        if closest.1 >= ShapeLibrary::SIMILARITY_WARNING_THRESHOLD {
            Some(closest)
        } else {
            None
        }
    }

    pub fn make_shape(
        &self,
        name: impl Into<String>,
        action: PadAction,
        rotation_invariant: bool,
    ) -> Option<ShapeDefinition> {
        if !self.is_complete() {
            return None;
        }
        let name = name.into();
        let templates = self
            .samples
            .iter()
            .map(|points| UnistrokeTemplate::new(name.clone(), points.clone(), rotation_invariant))
            .collect();
        Some(ShapeDefinition::new(
            name,
            action,
            templates,
            false,
            rotation_invariant,
        ))
    }
}

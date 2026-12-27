use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

use crate::layout::AppSettings;

/// Optional shared OpenSuite config at `~/.config/opensuite/config.json`.
pub struct OpenSuiteConfig;

impl OpenSuiteConfig {
    pub fn default_path() -> PathBuf {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        PathBuf::from(home).join(".config/opensuite/config.json")
    }

    pub fn merge_from_path(local: &AppSettings, path: impl AsRef<Path>) -> AppSettings {
        match fs::read(path) {
            Ok(data) => {
                Self::merge_from_bytes(local, Some(&data)).unwrap_or_else(|_| local.clone())
            }
            Err(_) => local.clone(),
        }
    }

    /// Overlay OpenSuite keys onto local OpenPad settings.
    /// Missing or invalid files leave `local` unchanged.
    pub fn merge_from_bytes(
        local: &AppSettings,
        data: Option<&[u8]>,
    ) -> Result<AppSettings, serde_json::Error> {
        let Some(data) = data else {
            return Ok(local.clone());
        };
        let value: serde_json::Value = match serde_json::from_slice(data) {
            Ok(value) => value,
            Err(_) => return Ok(local.clone()),
        };
        Ok(overlay(local, &value))
    }
}

fn overlay(local: &AppSettings, value: &serde_json::Value) -> AppSettings {
    let mut merged = local.clone();
    apply_object(&mut merged, value);
    if let Some(openpad) = value.get("openpad") {
        apply_object(&mut merged, openpad);
    }
    merged.edge_gestures = merged.edge_gestures.clamped();
    merged
}

fn apply_object(settings: &mut AppSettings, value: &serde_json::Value) {
    let Some(object) = value.as_object() else {
        return;
    };
    if let Some(paused) = object.get("paused").and_then(|value| value.as_bool()) {
        settings.paused = paused;
    }
    if let Some(check) = object
        .get("checkForUpdates")
        .and_then(|value| value.as_bool())
    {
        settings.check_for_updates = check;
    }
    if let Some(enabled) = object
        .get("edgeGesturesEnabled")
        .and_then(|value| value.as_bool())
    {
        settings.edge_gestures.enabled = enabled;
    }
    if let Some(edge) = object.get("edgeGestures") {
        if let Ok(parsed) = serde_json::from_value::<PartialEdge>(edge.clone()) {
            parsed.apply(&mut settings.edge_gestures);
        }
    }
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PartialEdge {
    enabled: Option<bool>,
    edge_width: Option<f64>,
    corner_size: Option<f64>,
    sensitivity: Option<f64>,
    top_left: Option<crate::action::PadAction>,
    top_right: Option<crate::action::PadAction>,
    bottom_left: Option<crate::action::PadAction>,
    bottom_right: Option<crate::action::PadAction>,
    left: Option<crate::binding::SliderBinding>,
    right: Option<crate::binding::SliderBinding>,
    top: Option<crate::binding::SliderBinding>,
    bottom: Option<crate::binding::SliderBinding>,
}

impl PartialEdge {
    fn apply(self, settings: &mut crate::edge::EdgeGestureSettings) {
        if let Some(enabled) = self.enabled {
            settings.enabled = enabled;
        }
        if let Some(edge_width) = self.edge_width {
            settings.edge_width = edge_width;
        }
        if let Some(corner_size) = self.corner_size {
            settings.corner_size = corner_size;
        }
        if let Some(sensitivity) = self.sensitivity {
            settings.sensitivity = sensitivity;
        }
        if let Some(action) = self.top_left {
            settings.top_left = action;
        }
        if let Some(action) = self.top_right {
            settings.top_right = action;
        }
        if let Some(action) = self.bottom_left {
            settings.bottom_left = action;
        }
        if let Some(action) = self.bottom_right {
            settings.bottom_right = action;
        }
        if let Some(binding) = self.left {
            settings.left = binding;
        }
        if let Some(binding) = self.right {
            settings.right = binding;
        }
        if let Some(binding) = self.top {
            settings.top = binding;
        }
        if let Some(binding) = self.bottom {
            settings.bottom = binding;
        }
    }
}

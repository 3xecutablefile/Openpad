use crate::layout::{AppSettings, PadLayout};

pub struct LayoutCodec;

impl LayoutCodec {
    pub fn export_layout(layout: &PadLayout) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec_pretty(layout)
    }

    pub fn import_layout(data: &[u8]) -> Result<PadLayout, serde_json::Error> {
        serde_json::from_slice(data)
    }

    pub fn export_settings(settings: &AppSettings) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec_pretty(settings)
    }

    pub fn import_settings(data: &[u8]) -> Result<AppSettings, serde_json::Error> {
        serde_json::from_slice(data)
    }
}

#[derive(Debug)]
pub enum ConfigArchiveError {
    EmptyLayouts,
    Json(serde_json::Error),
}

impl std::fmt::Display for ConfigArchiveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyLayouts => write!(f, "The file does not contain any layouts."),
            Self::Json(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for ConfigArchiveError {}

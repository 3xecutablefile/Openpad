use openpad_core::{AppSettings, LayoutCodec, OpenSuiteConfig, PresetCatalog};
use std::fs;
use std::path::PathBuf;

pub fn directory() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join("Library/Application Support/OpenPad")
}

pub fn file_path() -> PathBuf {
    directory().join("settings.json")
}

pub fn load() -> AppSettings {
    let local = match fs::read(file_path()) {
        Ok(data) => LayoutCodec::import_settings(&data)
            .unwrap_or_else(|_| PresetCatalog::factory_settings()),
        Err(_) => PresetCatalog::factory_settings(),
    };
    OpenSuiteConfig::merge_from_path(&local, OpenSuiteConfig::default_path())
}

pub fn save(settings: &AppSettings) {
    let _ = fs::create_dir_all(directory());
    if let Ok(data) = LayoutCodec::export_settings(settings) {
        let _ = fs::write(file_path(), data);
    }
}

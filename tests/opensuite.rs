use openpad_core::*;

#[test]
fn missing_opensuite_config_leaves_local_settings_unchanged() {
    let local = PresetCatalog::factory_settings();
    let merged = OpenSuiteConfig::merge_from_bytes(&local, None).unwrap();
    assert_eq!(merged.edge_gestures.enabled, local.edge_gestures.enabled);
    assert_eq!(merged.trigger_key, local.trigger_key);
}

#[test]
fn invalid_opensuite_config_falls_back_to_local_settings() {
    let local = PresetCatalog::factory_settings();
    let merged = OpenSuiteConfig::merge_from_bytes(&local, Some(b"{not json")).unwrap();
    assert_eq!(merged.trigger_key, local.trigger_key);
    assert!(!merged.edge_gestures.enabled);
}

#[test]
fn opensuite_openpad_block_overlays_edge_settings() {
    let local = PresetCatalog::factory_settings();
    let json = br#"{
        "openpad": {
            "edgeGestures": {
                "enabled": true,
                "edgeWidth": 0.06,
                "sensitivity": 1.5,
                "topLeft": { "spotlight": {} }
            }
        }
    }"#;
    let merged = OpenSuiteConfig::merge_from_bytes(&local, Some(json)).unwrap();
    assert!(merged.edge_gestures.enabled);
    assert!((merged.edge_gestures.edge_width - 0.06).abs() < 0.0001);
    assert!((merged.edge_gestures.sensitivity - 1.5).abs() < 0.0001);
    assert_eq!(merged.edge_gestures.top_left, PadAction::Spotlight);
    assert_eq!(merged.trigger_key, local.trigger_key);
}

#[test]
fn opensuite_shared_flags_can_enable_edge_gestures() {
    let local = PresetCatalog::factory_settings();
    let json = br#"{ "edgeGesturesEnabled": true, "paused": false }"#;
    let merged = OpenSuiteConfig::merge_from_bytes(&local, Some(json)).unwrap();
    assert!(merged.edge_gestures.enabled);
}

#[test]
fn legacy_settings_json_still_loads_without_edge_keys() {
    let settings = PresetCatalog::factory_settings();
    let data = LayoutCodec::export_settings(&settings).unwrap();
    let mut object: serde_json::Value = serde_json::from_slice(&data).unwrap();
    object.as_object_mut().unwrap().remove("edgeGestures");
    object.as_object_mut().unwrap().remove("checkForUpdates");
    let decoded = LayoutCodec::import_settings(&serde_json::to_vec(&object).unwrap()).unwrap();
    assert!(!decoded.edge_gestures.enabled);
    assert!(decoded.check_for_updates);
    assert_eq!(decoded.edge_gestures.top_left, PadAction::MissionControl);
    assert_eq!(decoded.edge_gestures.top_right, PadAction::Mute);
    assert_eq!(decoded.edge_gestures.bottom_left, PadAction::LockScreen);
    assert_eq!(decoded.edge_gestures.bottom_right, PadAction::Spotlight);
}

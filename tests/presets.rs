use openpad_core::*;

#[test]
fn applying_a_catalog_preset_updates_default_layout_and_live_engine() {
    let mut settings = PresetCatalog::factory_settings();
    let everyday_id = settings.default_layout_id;
    let mut engine = PadEngine::new(settings.clone());
    engine.set_frontmost_bundle_identifier(Some("com.apple.Safari".into()));
    assert_eq!(engine.current_layout().name, "Safari");

    assert!(settings.apply_catalog_preset("media"));
    assert_ne!(settings.default_layout_id, everyday_id);
    let media = settings
        .layouts
        .iter()
        .find(|layout| layout.id == settings.default_layout_id)
        .expect("media layout");
    assert_eq!(media.name, "Media");
    assert_eq!(media.preset_identifier.as_deref(), Some("media"));

    engine.apply_user_preset(settings.clone());
    assert_eq!(
        engine.settings.default_layout_id,
        settings.default_layout_id
    );
    assert_eq!(engine.current_layout().name, "Media");
    assert_eq!(
        engine.current_layout().left_slider.binding,
        SliderBinding::MediaScrub
    );

    engine.set_trigger_held(true);
    engine.handle_frame(&TrackpadFrame::new(vec![TrackpadTouch::new(1, 0.03, 0.70)]));
    let moved = engine.handle_frame(&TrackpadFrame::new(vec![TrackpadTouch::new(1, 0.03, 0.40)]));
    assert!(
        moved.actions.iter().any(|action| matches!(
            action,
            PadAction::KeyboardShortcut {
                key_code: 123 | 124,
                ..
            }
        )),
        "Media preset should scrub on the left slider, got {:?}",
        moved.actions
    );
}

#[test]
fn starter_preset_ids_resolve_to_the_same_layouts_as_the_catalog() {
    let mut settings = PresetCatalog::factory_settings();
    assert!(settings.apply_catalog_preset("starter-productivity"));
    let layout = settings
        .layouts
        .iter()
        .find(|layout| layout.id == settings.default_layout_id)
        .unwrap();
    assert_eq!(layout.name, "Everyday");
    assert_eq!(layout.preset_identifier.as_deref(), Some("everyday"));
}

#[test]
fn applying_a_custom_preset_updates_default_layout_id() {
    let mut settings = PresetCatalog::factory_settings();
    let saved = CustomPresetLibrary::save_current("Desk", &settings);
    let custom_id = saved.id;
    settings.custom_presets.push(saved);
    assert!(settings.apply_custom_preset(custom_id));
    let layout = settings
        .layouts
        .iter()
        .find(|layout| layout.id == settings.default_layout_id)
        .unwrap();
    assert_eq!(layout.name, "Desk");

    let mut engine = PadEngine::new(PresetCatalog::factory_settings());
    engine.apply_user_preset(settings.clone());
    assert_eq!(engine.current_layout().name, "Desk");
}

#[test]
fn selected_preset_index_tracks_the_active_default_layout() {
    let mut settings = PresetCatalog::factory_settings();
    let everyday = settings.selected_preset_index();
    assert!(settings.apply_catalog_preset("browsing"));
    let browsing = settings.selected_preset_index();
    assert_ne!(everyday, browsing);
    let titles = PresetCatalog::popup_titles(&settings);
    assert_eq!(titles[browsing], "Browsing");
}

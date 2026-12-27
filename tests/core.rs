use openpad_core::*;

fn frame(x: f64, y: f64) -> TrackpadFrame {
    TrackpadFrame::new(vec![TrackpadTouch::new(1, x, y)])
}

fn jitter(points: &[PadPoint]) -> Vec<PadPoint> {
    points
        .iter()
        .enumerate()
        .map(|(index, point)| {
            let delta = if index % 2 == 0 { 0.008 } else { -0.006 };
            PadPoint::new(point.x + delta, point.y - delta / 2.0)
        })
        .collect()
}

#[test]
fn trackpad_passes_through_until_modifier_held() {
    let mut engine = PadEngine::default();
    let output = engine.handle_frame(&frame(0.96, 0.4));
    assert!(!output.suppress_pointer);
    assert!(output.actions.is_empty());
}

#[test]
fn single_finger_on_enabled_slider_suppresses_pointer() {
    let mut engine = PadEngine::default();
    engine.set_trigger_held(true);
    let output = engine.handle_frame(&frame(0.97, 0.40));
    assert!(output.suppress_pointer);
    assert_eq!(output.hud.active_zone, PadZone::RightEdge);
}

#[test]
fn multi_finger_always_passes_through() {
    let mut engine = PadEngine::default();
    engine.set_trigger_held(true);
    let output = engine.handle_frame(&TrackpadFrame::new(vec![
        TrackpadTouch::new(1, 0.97, 0.4),
        TrackpadTouch::new(2, 0.90, 0.5),
    ]));
    assert!(!output.suppress_pointer);
    assert!(output.actions.is_empty());
}

#[test]
fn disabled_zone_does_not_suppress() {
    let mut settings = PresetCatalog::factory_settings();
    settings.layouts[0].zones.right_edge = false;
    settings.default_layout_id = settings.layouts[0].id;
    let mut engine = PadEngine::new(settings);
    engine.set_trigger_held(true);
    let output = engine.handle_frame(&frame(0.97, 0.4));
    assert!(!output.suppress_pointer);
}

#[test]
fn slider_drag_emits_volume_steps_and_haptic() {
    let mut engine = PadEngine::default();
    engine.set_trigger_held(true);
    engine.handle_frame(&frame(0.97, 0.20));
    let moved = engine.handle_frame(&frame(0.97, 0.40));
    assert!(moved.actions.contains(&PadAction::VolumeUp));
    assert!(moved.haptic_tick);
}

#[test]
fn slider_clutch_continues_from_previous_position_after_lift() {
    let mut engine = PadEngine::default();
    engine.set_trigger_held(true);
    engine.handle_frame(&frame(0.97, 0.70));
    let first_drag = engine.handle_frame(&frame(0.97, 0.40));
    assert!((first_drag.hud.slider_level.unwrap() - 0.40).abs() < 0.001);
    assert!((first_drag.hud.finger.unwrap().y - 0.40).abs() < 0.001);
    assert!(first_drag.actions.contains(&PadAction::VolumeDown));

    engine.handle_frame(&TrackpadFrame::new(vec![]));

    let retouch = engine.handle_frame(&frame(0.97, 0.80));
    assert!((retouch.hud.slider_level.unwrap() - 0.40).abs() < 0.001);
    assert!((retouch.hud.finger.unwrap().y - 0.40).abs() < 0.001);
    assert!(retouch.actions.is_empty());

    let second_drag = engine.handle_frame(&frame(0.97, 0.50));
    assert!((second_drag.hud.slider_level.unwrap() - 0.10).abs() < 0.001);
    assert!((second_drag.hud.finger.unwrap().y - 0.10).abs() < 0.001);
    assert!(second_drag.actions.contains(&PadAction::VolumeDown));
    assert!(!second_drag.actions.contains(&PadAction::VolumeUp));
}

#[test]
fn slider_clutch_resets_only_when_pad_deactivates() {
    let mut engine = PadEngine::default();
    engine.set_trigger_held(true);
    engine.handle_frame(&frame(0.97, 0.70));
    engine.handle_frame(&frame(0.97, 0.40));
    engine.handle_frame(&TrackpadFrame::new(vec![]));
    engine.set_trigger_held(false);

    engine.set_trigger_held(true);
    let restarted = engine.handle_frame(&frame(0.97, 0.80));
    assert!((restarted.hud.slider_level.unwrap() - 0.80).abs() < 0.001);
    assert!((restarted.hud.finger.unwrap().y - 0.80).abs() < 0.001);
}

#[test]
fn top_button_fires_on_lift() {
    let mut engine = PadEngine::default();
    engine.set_trigger_held(true);
    engine.handle_frame(&frame(0.50, 0.95));
    let lifted = engine.handle_frame(&TrackpadFrame::new(vec![]));
    assert_eq!(lifted.actions, vec![PadAction::PlayPause]);
}

#[test]
fn unrecognized_stroke_fires_nothing() {
    let mut engine = PadEngine::default();
    engine.set_trigger_held(true);
    engine.handle_frame(&frame(0.30, 0.30));
    engine.handle_frame(&frame(0.70, 0.32));
    engine.handle_frame(&frame(0.28, 0.70));
    engine.handle_frame(&frame(0.72, 0.40));
    let lifted = engine.handle_frame(&TrackpadFrame::new(vec![]));
    assert!(lifted.actions.is_empty());
}

#[test]
fn circle_stroke_fires_mission_control() {
    let mut engine = PadEngine::default();
    engine.set_trigger_held(true);
    for point in ShapeLibrary::circle_points(48) {
        engine.handle_frame(&frame(point.x, point.y));
    }
    let lifted = engine.handle_frame(&TrackpadFrame::new(vec![]));
    assert_eq!(lifted.actions, vec![PadAction::MissionControl]);
}

#[test]
fn releasing_modifier_restores_normal_trackpad() {
    let mut engine = PadEngine::default();
    engine.set_trigger_held(true);
    engine.handle_frame(&frame(0.97, 0.4));
    engine.set_trigger_held(false);
    let output = engine.handle_frame(&frame(0.97, 0.5));
    assert!(!output.suppress_pointer);
}

#[test]
fn per_app_layout_falls_back_to_default() {
    let mut engine = PadEngine::new(PresetCatalog::factory_settings());
    engine.set_frontmost_bundle_identifier(Some("com.apple.Safari".into()));
    assert_eq!(engine.current_layout().name, "Safari");
    engine.set_frontmost_bundle_identifier(Some("com.unknown.app".into()));
    assert_eq!(engine.current_layout().name, "Everyday");
}

#[test]
fn entering_a_zone_emits_haptic_tick() {
    let mut engine = PadEngine::default();
    engine.set_trigger_held(true);
    let output = engine.handle_frame(&frame(0.97, 0.40));
    assert!(output.haptic_tick);
    assert_eq!(output.hud.active_zone, PadZone::RightEdge);
    assert_eq!(output.hud.finger, Some(PadPoint::new(0.97, 0.40)));
}

#[test]
fn top_button_hover_shows_action_before_lift() {
    let mut engine = PadEngine::default();
    engine.set_trigger_held(true);
    let hovered = engine.handle_frame(&frame(0.50, 0.95));
    assert_eq!(hovered.hud.hovered_button.as_deref(), Some("Play/Pause"));
    assert_eq!(hovered.hud.hovered_action.as_deref(), Some("Play/Pause"));
    assert!(hovered.actions.is_empty());
    let lifted = engine.handle_frame(&TrackpadFrame::new(vec![]));
    assert_eq!(lifted.actions, vec![PadAction::PlayPause]);
    assert!(lifted.hud.confirmation_flash);
}

#[test]
fn single_centered_top_button_fires_from_either_side() {
    let mut engine = PadEngine::default();
    engine.set_trigger_held(true);
    assert_eq!(engine.current_layout().buttons.len(), 1);
    engine.handle_frame(&frame(0.08, 0.95));
    let left_lift = engine.handle_frame(&TrackpadFrame::new(vec![]));
    assert_eq!(left_lift.actions, vec![PadAction::PlayPause]);

    engine.handle_frame(&frame(0.92, 0.95));
    let right_lift = engine.handle_frame(&TrackpadFrame::new(vec![]));
    assert_eq!(right_lift.actions, vec![PadAction::PlayPause]);
}

#[test]
fn paused_engine_ignores_touches() {
    let mut engine = PadEngine::default();
    engine.set_paused(true);
    engine.set_trigger_held(true);
    let output = engine.handle_frame(&frame(0.97, 0.4));
    assert!(!output.suppress_pointer);
}

#[test]
fn mock_provider_delivers_frames_without_hardware() {
    let mut provider = MockTrackpadInputProvider::new();
    let received = std::sync::Arc::new(std::sync::Mutex::new(None));
    let received_clone = received.clone();
    provider.on_frame = Some(Box::new(move |frame| {
        *received_clone.lock().unwrap() = Some(frame);
    }));
    provider.start();
    provider.emit_touches(vec![TrackpadTouch::new(7, 0.2, 0.3)]);
    assert_eq!(received.lock().unwrap().as_ref().unwrap().touches[0].id, 7);
    provider.stop();
    assert!(!provider.is_running);
}

#[test]
fn top_bar_wins_over_side_edges() {
    assert_eq!(
        ZoneHitTester::zone(
            PadPoint::new(0.02, 0.95),
            ZoneMetrics::default(),
            ZoneEnablement::default(),
            PadZone::None,
            0.0
        ),
        PadZone::TopButtons
    );
}

#[test]
fn zone_edges_and_middle() {
    let metrics = ZoneMetrics::default();
    let enabled = ZoneEnablement::default();
    assert_eq!(
        ZoneHitTester::zone(
            PadPoint::new(0.04, 0.5),
            metrics,
            enabled,
            PadZone::None,
            0.0
        ),
        PadZone::LeftEdge
    );
    assert_eq!(
        ZoneHitTester::zone(
            PadPoint::new(0.96, 0.5),
            metrics,
            enabled,
            PadZone::None,
            0.0
        ),
        PadZone::RightEdge
    );
    assert_eq!(
        ZoneHitTester::zone(
            PadPoint::new(0.5, 0.5),
            metrics,
            enabled,
            PadZone::None,
            0.0
        ),
        PadZone::MiddleDraw
    );
}

#[test]
fn bottom_edge_when_enabled() {
    let enabled = ZoneEnablement {
        bottom_edge: true,
        ..ZoneEnablement::default()
    };
    assert_eq!(
        ZoneHitTester::zone(
            PadPoint::new(0.5, 0.04),
            ZoneMetrics::default(),
            enabled,
            PadZone::None,
            0.0
        ),
        PadZone::BottomEdge
    );
}

#[test]
fn disabled_zones_act_like_normal_trackpad() {
    let enabled = ZoneEnablement {
        left_edge: false,
        right_edge: true,
        bottom_edge: false,
        top_buttons: true,
        middle_draw: true,
    };
    assert_eq!(
        ZoneHitTester::zone(
            PadPoint::new(0.03, 0.5),
            ZoneMetrics::default(),
            enabled,
            PadZone::None,
            0.0
        ),
        PadZone::None
    );
    assert_eq!(
        ZoneHitTester::zone(
            PadPoint::new(0.5, 0.03),
            ZoneMetrics::default(),
            enabled,
            PadZone::None,
            0.0
        ),
        PadZone::MiddleDraw
    );
}

#[test]
fn hysteresis_keeps_previous_zone_near_the_border() {
    let metrics = ZoneMetrics::default();
    let just_inside_middle = PadPoint::new(metrics.edge_width + 0.01, 0.5);
    assert_eq!(
        ZoneHitTester::zone(
            just_inside_middle,
            metrics,
            ZoneEnablement::default(),
            PadZone::None,
            0.0
        ),
        PadZone::MiddleDraw
    );
    assert_eq!(
        ZoneHitTester::zone(
            just_inside_middle,
            metrics,
            ZoneEnablement::default(),
            PadZone::LeftEdge,
            ZoneHitTester::DEFAULT_HYSTERESIS
        ),
        PadZone::LeftEdge
    );
}

#[test]
fn hysteresis_releases_after_leaving_the_band() {
    assert_eq!(
        ZoneHitTester::zone(
            PadPoint::new(0.5, 0.5),
            ZoneMetrics::default(),
            ZoneEnablement::default(),
            PadZone::LeftEdge,
            ZoneHitTester::DEFAULT_HYSTERESIS
        ),
        PadZone::MiddleDraw
    );
}

#[test]
fn slider_quantizes_travel_into_steps() {
    let mut engine = SliderEngine::new(SliderConfiguration::new(0.1, false));
    engine.begin(0.10);
    assert_eq!(engine.update(0.10).steps, 0);
    let up = engine.update(0.31);
    assert_eq!(up.steps, 2);
    assert!(up.did_tick);
    assert_eq!(engine.update(0.09).steps, -2);
}

#[test]
fn invert_flips_direction() {
    let mut engine = SliderEngine::new(SliderConfiguration::new(0.1, true));
    engine.begin(0.2);
    assert!(engine.update(0.5).steps < 0);
}

#[test]
fn resume_from_preserved_level_does_not_jump() {
    let mut engine = SliderEngine::new(SliderConfiguration::new(0.1, false));
    engine.begin(0.40);
    engine.end();
    engine.begin(0.40);
    let stay = engine.update(0.40);
    assert_eq!(stay.steps, 0);
    assert!((stay.level - 0.40).abs() < 0.001);
    let down = engine.update(0.10);
    assert_eq!(down.steps, -3);
    assert!((down.level - 0.10).abs() < 0.001);
}

#[test]
fn volume_binding_maps_steps_to_actions() {
    assert_eq!(SliderBinding::Volume.action_for(1), PadAction::VolumeUp);
    assert_eq!(SliderBinding::Volume.action_for(-1), PadAction::VolumeDown);
    assert_eq!(SliderBinding::SwitchTabs.action_for(1), PadAction::NextTab);
    assert_eq!(SliderBinding::UndoRedo.action_for(-1), PadAction::Undo);
}

#[test]
fn button_row_widths_and_hysteresis() {
    let buttons: Vec<_> = (0..4)
        .map(|index| {
            PadButton::new(format!("B{index}"), PadAction::None).with_width(if index == 0 {
                4.0
            } else {
                1.0
            })
        })
        .collect();
    let widths = ButtonRow::normalized_widths(&buttons);
    assert_eq!(widths.len(), 4);
    for width in widths {
        assert!((width - 0.25).abs() < 0.0001);
    }

    let three = vec![
        PadButton::new("A", PadAction::None).with_width(1.0),
        PadButton::new("B", PadAction::None).with_width(2.0),
        PadButton::new("C", PadAction::None).with_width(1.0),
    ];
    let widths = ButtonRow::normalized_widths(&three);
    assert!((widths[0] - 0.25).abs() < 0.0001);
    assert!((widths[1] - 0.50).abs() < 0.0001);
    assert_eq!(ButtonRow::button(0.10, &three).unwrap().label, "A");
    assert_eq!(ButtonRow::button(0.50, &three).unwrap().label, "B");
    assert_eq!(ButtonRow::button(0.90, &three).unwrap().label, "C");

    let equal = vec![
        PadButton::new("A", PadAction::None),
        PadButton::new("B", PadAction::None),
        PadButton::new("C", PadAction::None),
    ];
    assert_eq!(ButtonRow::button_index(0.34, &equal, None, 0.0), Some(1));
    assert_eq!(
        ButtonRow::button_index(0.34, &equal, Some(0), ButtonRow::DEFAULT_HYSTERESIS),
        Some(0)
    );
    assert_eq!(
        ButtonRow::button_index(0.50, &equal, Some(0), ButtonRow::DEFAULT_HYSTERESIS),
        Some(1)
    );
}

#[test]
fn single_button_maps_the_whole_top_bar_and_is_centered() {
    let buttons = vec![PadButton::new("Play/Pause", PadAction::PlayPause)];
    assert_eq!(ButtonRow::normalized_widths(&buttons), vec![1.0]);
    assert_eq!(ButtonRow::button_index(0.02, &buttons, None, 0.0), Some(0));
    assert_eq!(ButtonRow::button_index(0.98, &buttons, None, 0.0), Some(0));
    let slots = ButtonRow::visual_slots(&buttons);
    assert_eq!(slots.len(), 1);
    assert!((slots[0].1 - ButtonRow::SINGLE_BUTTON_VISUAL_WIDTH).abs() < 0.0001);
    assert!((slots[0].0 + slots[0].1 / 2.0 - 0.5).abs() < 0.0001);
}

#[test]
fn recognizer_matches_built_in_shapes() {
    let shapes = ShapeLibrary::built_in_shapes();
    let circle =
        ShapeLibrary::match_stroke(&jitter(&ShapeLibrary::circle_points(48)), &shapes, 0.80);
    assert_eq!(circle.unwrap().shape.name, "Circle");
    let check =
        ShapeLibrary::match_stroke(&jitter(&ShapeLibrary::checkmark_points()), &shapes, 0.80);
    assert_eq!(check.unwrap().shape.name, "Checkmark");
    let zed = ShapeLibrary::match_stroke(&jitter(&ShapeLibrary::z_points()), &shapes, 0.80);
    assert_eq!(zed.unwrap().shape.name, "Z");
    let up = ShapeLibrary::match_stroke(&ShapeLibrary::swipe_up_points(), &shapes, 0.80);
    assert_eq!(up.unwrap().shape.name, "Swipe Up");
    let down: Vec<_> = ShapeLibrary::swipe_up_points()
        .into_iter()
        .map(|point| PadPoint::new(point.x, 1.0 - point.y))
        .collect();
    let down_match = ShapeLibrary::match_stroke(&down, &shapes, 0.86);
    assert_ne!(
        down_match.map(|matched| matched.shape.name),
        Some("Swipe Up".into())
    );
}

#[test]
fn trainer_requires_three_samples_and_warns_on_similarity() {
    let mut trainer = ShapeTrainer::default();
    assert!(!trainer.add_sample(vec![PadPoint::new(0.0, 0.0)]));
    assert!(trainer.add_sample(ShapeLibrary::circle_points(48)));
    assert!(trainer.add_sample(jitter(&ShapeLibrary::circle_points(48))));
    assert!(trainer.add_sample(ShapeLibrary::circle_points(48)));
    assert!(trainer.is_complete());
    let warning = trainer.similarity_warning(&ShapeLibrary::built_in_shapes());
    assert_eq!(warning.unwrap().0.name, "Circle");
    let shape = trainer.make_shape("My Circle", PadAction::Spotlight, true);
    assert_eq!(shape.unwrap().templates.len(), 3);
}

#[test]
fn legacy_settings_json_still_loads_without_new_keys() {
    let settings = PresetCatalog::factory_settings();
    let data = LayoutCodec::export_settings(&settings).unwrap();
    let mut object: serde_json::Value = serde_json::from_slice(&data).unwrap();
    let map = object.as_object_mut().unwrap();
    for key in [
        "triggerMode",
        "closeWindowBehavior",
        "hudOpacity",
        "hudScale",
        "customPresets",
        "freezeCursorWhileActive",
    ] {
        map.remove(key);
    }
    if let Some(layouts) = map
        .get_mut("layouts")
        .and_then(|value| value.as_array_mut())
    {
        for layout in layouts {
            if let Some(buttons) = layout
                .get_mut("buttons")
                .and_then(|value| value.as_array_mut())
            {
                for button in buttons {
                    if let Some(button) = button.as_object_mut() {
                        button.remove("symbolName");
                        button.remove("tintHex");
                        button.remove("isEnabled");
                    }
                }
            }
        }
    }
    let stripped = serde_json::to_vec(&object).unwrap();
    let decoded = LayoutCodec::import_settings(&stripped).unwrap();
    assert_eq!(decoded.trigger_key, ModifierKey::RightOption);
    assert_eq!(decoded.trigger_mode, TriggerMode::Hold);
    assert_eq!(
        decoded.close_window_behavior,
        CloseWindowBehavior::KeepInDock
    );
    assert!((decoded.hud_opacity - 1.0).abs() < 0.001);
    assert!(decoded.freeze_cursor_while_active);
    assert!(decoded.layouts[0].buttons[0].is_enabled);
    assert!(decoded.layouts[0].buttons[0].symbol_name.is_none());
}

#[test]
fn legacy_pad_button_json_still_loads() {
    let json = br#"{"id":"00000000-0000-0000-0000-000000000001","label":"Play","action":{"playPause":{}},"relativeWidth":1}"#;
    let button: PadButton = serde_json::from_slice(json).unwrap();
    assert_eq!(button.label, "Play");
    assert_eq!(button.action, PadAction::PlayPause);
    assert!(button.is_enabled);
    assert!(button.symbol_name.is_none());
}

#[test]
fn settings_round_trip_preserves_gui_fields() {
    let mut settings = PresetCatalog::factory_settings();
    settings.trigger_mode = TriggerMode::Toggle;
    settings.close_window_behavior = CloseWindowBehavior::MenuBarOnly;
    settings.hud_opacity = 0.7;
    settings.hud_scale = 1.2;
    settings.freeze_cursor_while_active = false;
    settings.layouts[0].buttons[0].symbol_name = Some("backward.fill".into());
    settings.layouts[0].buttons[0].tint_hex = Some("#FF5500".into());
    settings.layouts[0].buttons[0].is_enabled = false;
    settings.custom_presets = vec![CustomPreset::new("Desk", settings.layouts[0].clone())];
    let data = LayoutCodec::export_settings(&settings).unwrap();
    let decoded = LayoutCodec::import_settings(&data).unwrap();
    assert_eq!(decoded.trigger_mode, TriggerMode::Toggle);
    assert_eq!(
        decoded.close_window_behavior,
        CloseWindowBehavior::MenuBarOnly
    );
    assert!((decoded.hud_opacity - 0.7).abs() < 0.001);
    assert!(!decoded.freeze_cursor_while_active);
    assert_eq!(decoded.custom_presets[0].name, "Desk");
}

#[test]
fn config_archive_rejects_empty_layouts() {
    let json = br#"{"triggerKey":"rightOption","launchAtLogin":false,"hapticsEnabled":true,"hudMode":"minimal","hudPosition":"bottomCenter","paused":false,"recognitionThreshold":0.86,"defaultLayoutID":"00000000-0000-0000-0000-000000000099","layouts":[],"appRules":[],"globalShapes":[]}"#;
    assert!(ConfigArchive::import_settings(json).is_err());
}

#[test]
fn url_and_trigger_and_presets() {
    assert!(URLValidation::is_valid("https://openpad.app"));
    assert!(URLValidation::is_valid("http://localhost:8080/path"));
    assert!(!URLValidation::is_valid("not a url"));
    assert!(!URLValidation::is_valid("ftp://example.com"));

    let mut gate = TriggerGate::new(TriggerMode::Hold);
    assert!(gate.update(true));
    gate.force_deactivate();
    assert!(!gate.update(true));
    assert!(!gate.update(false));
    assert!(gate.update(true));

    let mut toggle = TriggerGate::new(TriggerMode::Toggle);
    assert!(toggle.update(true));
    assert!(toggle.update(false));
    assert!(!toggle.update(true));

    assert!(PresetCatalog::factory_settings().freeze_cursor_while_active);
    assert_eq!(PresetCatalog::factory_settings().hud_mode, HUDMode::FullPad);
    assert!(PresetCatalog::ALL.len() >= 20);
    assert_eq!(PadLayout::default_buttons().len(), 1);
    for preset in PresetCatalog::ALL {
        let layout = preset.make_layout();
        if layout.zones.top_buttons {
            assert_eq!(
                layout.buttons.len(),
                1,
                "{} should ship with one centered top button",
                preset.name
            );
        } else {
            assert!(layout.buttons.is_empty());
        }
    }
}

#[test]
fn disabled_top_button_does_not_fire() {
    let mut settings = PresetCatalog::factory_settings();
    settings.layouts[0].buttons[0].is_enabled = false;
    settings.default_layout_id = settings.layouts[0].id;
    let mut engine = PadEngine::new(settings);
    engine.set_trigger_held(true);
    engine.handle_frame(&frame(0.50, 0.95));
    let lifted = engine.handle_frame(&TrackpadFrame::new(vec![]));
    assert!(lifted.actions.is_empty());
}

#[test]
fn activity_log_and_shortcuts() {
    let mut log = ActivityLog::new(50);
    for index in 0..55 {
        log.append(ActivityKind::Action, format!("event {index}"));
    }
    assert_eq!(log.entries.len(), 50);
    assert_eq!(log.entries[0].message, "event 5");
    assert_eq!(
        ShortcutFormatting::display(
            21,
            ShortcutModifiers::COMMAND.union(ShortcutModifiers::SHIFT)
        ),
        "⇧⌘4"
    );
}

#[test]
fn custom_preset_helpers_and_modifier_flags() {
    let mut settings = PresetCatalog::factory_settings();
    let saved = CustomPresetLibrary::save_current("Mine", &settings);
    settings.custom_presets.push(saved.clone());
    CustomPresetLibrary::rename(saved.id, "Renamed", &mut settings);
    assert_eq!(settings.custom_presets[0].name, "Renamed");
    let copy = CustomPresetLibrary::duplicate(saved.id, &mut settings).unwrap();
    assert_eq!(copy.name, "Renamed Copy");
    CustomPresetLibrary::delete(saved.id, &mut settings);
    assert_eq!(settings.custom_presets.len(), 1);

    assert!(ModifierKey::RightOption.is_held(0x40));
    assert!(!ModifierKey::RightOption.is_held(0x20));
    assert!(ModifierKey::Fn.is_held(0x0080_0000));
}

#[test]
fn cursor_freeze_logic_pins_and_restores() {
    let mut freeze = CursorFreezeLogic::new();
    assert!(!freeze.is_frozen());
    assert_eq!(freeze.freeze((10.0, 20.0)), (10.0, 20.0));
    assert!(freeze.is_frozen());
    assert_eq!(freeze.freeze((99.0, 99.0)), (10.0, 20.0));
    assert_eq!(freeze.pin(), Some((10.0, 20.0)));
    assert_eq!(freeze.restore(), Some((10.0, 20.0)));
    assert!(!freeze.is_frozen());
    assert_eq!(freeze.pin(), None);

    assert_eq!(
        PointerDecision::decide(false, true, true),
        PointerDecision::PassThrough
    );
    assert_eq!(
        PointerDecision::decide(true, true, false),
        PointerDecision::SuppressAndPin
    );
    assert_eq!(
        PointerDecision::decide(true, false, true),
        PointerDecision::Suppress
    );
    assert_eq!(EventTapPreference::ORDER[0], EventTapPreference::Hid);
    assert_eq!(EventTapPreference::ORDER[1], EventTapPreference::Session);
    assert!(!openpad_core::cursor_freeze::pad_is_engaged(false, false));
    assert!(openpad_core::cursor_freeze::pad_is_engaged(true, false));
}

#[test]
fn idle_handle_frame_does_not_need_a_session() {
    let mut engine = PadEngine::default();
    for _ in 0..32 {
        let output = engine.handle_frame(&frame(0.5, 0.5));
        assert!(!output.suppress_pointer);
        assert!(!output.hud.is_visible);
    }
}

#[test]
fn layout_json_round_trip_and_catalog() {
    let layout = PresetCatalog::layout("browsing").unwrap();
    let data = LayoutCodec::export_layout(&layout).unwrap();
    let decoded = LayoutCodec::import_layout(&data).unwrap();
    assert_eq!(decoded.name, "Browsing");
    let json = String::from_utf8(data).unwrap();
    assert!(json.contains("Browsing"));

    let titles: Vec<_> = ActionCatalog::items()
        .into_iter()
        .map(|item| item.title)
        .collect();
    for required in [
        "Play/Pause",
        "Mission Control",
        "Copy",
        "New Tab",
        "Screenshot",
        "Lock Screen",
    ] {
        assert!(titles.contains(&required), "Missing action {required}");
    }
}

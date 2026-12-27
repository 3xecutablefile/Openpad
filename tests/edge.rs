use openpad_core::*;

fn timed(timestamp: f64, x: f64, y: f64) -> TrackpadFrame {
    TrackpadFrame {
        timestamp,
        touches: vec![TrackpadTouch::new(1, x, y)],
    }
}

fn lift(timestamp: f64) -> TrackpadFrame {
    TrackpadFrame {
        timestamp,
        touches: vec![],
    }
}

fn enabled_engine() -> PadEngine {
    let mut settings = PresetCatalog::factory_settings();
    settings.edge_gestures.enabled = true;
    PadEngine::new(settings)
}

#[test]
fn edge_gestures_are_off_by_default() {
    let settings = PresetCatalog::factory_settings();
    assert!(!settings.edge_gestures.enabled);
    let mut engine = PadEngine::new(settings);
    let output = engine.handle_frame(&timed(1.0, 0.97, 0.40));
    assert!(!output.suppress_pointer);
    assert!(output.actions.is_empty());
}

#[test]
fn right_edge_slide_changes_volume_without_the_pad_trigger() {
    let mut engine = enabled_engine();
    engine.handle_frame(&timed(1.00, 0.97, 0.20));
    let moved = engine.handle_frame(&timed(1.05, 0.97, 0.45));
    assert!(moved.suppress_pointer);
    assert!(moved.actions.contains(&PadAction::VolumeUp));
}

#[test]
fn left_edge_slide_changes_brightness() {
    let mut engine = enabled_engine();
    engine.handle_frame(&timed(1.00, 0.03, 0.70));
    let moved = engine.handle_frame(&timed(1.05, 0.03, 0.40));
    assert!(moved.actions.contains(&PadAction::BrightnessDown));
}

#[test]
fn top_edge_slide_changes_keyboard_backlight() {
    let mut engine = enabled_engine();
    engine.handle_frame(&timed(1.00, 0.30, 0.97));
    let moved = engine.handle_frame(&timed(1.05, 0.62, 0.97));
    assert!(moved.actions.contains(&PadAction::KeyboardBrightnessUp));
}

#[test]
fn bottom_edge_slide_scrubs_or_skips_media() {
    let mut engine = enabled_engine();
    engine.handle_frame(&timed(1.00, 0.30, 0.03));
    let moved = engine.handle_frame(&timed(1.05, 0.62, 0.03));
    assert!(
        moved.actions.iter().any(|action| matches!(
            action,
            PadAction::NextTrack | PadAction::KeyboardShortcut { key_code: 124, .. }
        )),
        "bottom-edge slide should scrub or skip forward, got {:?}",
        moved.actions
    );
}

#[test]
fn tap_on_an_edge_does_not_steal_the_pointer() {
    let mut engine = enabled_engine();
    engine.handle_frame(&timed(1.00, 0.97, 0.40));
    let lifted = engine.handle_frame(&lift(1.08));
    assert!(!lifted.suppress_pointer);
    assert!(lifted.actions.is_empty());
}

#[test]
fn two_finger_scroll_near_an_edge_passes_through() {
    let mut engine = enabled_engine();
    let output = engine.handle_frame(&TrackpadFrame {
        timestamp: 1.0,
        touches: vec![
            TrackpadTouch::new(1, 0.97, 0.40),
            TrackpadTouch::new(2, 0.90, 0.50),
        ],
    });
    assert!(!output.suppress_pointer);
    assert!(output.actions.is_empty());
}

#[test]
fn pad_mode_suppresses_always_on_edge_gestures() {
    let mut engine = enabled_engine();
    engine.set_trigger_held(true);
    engine.handle_frame(&timed(1.00, 0.97, 0.20));
    let moved = engine.handle_frame(&timed(1.05, 0.97, 0.45));
    assert_eq!(moved.hud.active_zone, PadZone::RightEdge);
    assert!(moved.actions.contains(&PadAction::VolumeUp));
}

#[test]
fn releasing_the_pad_returns_to_edge_gestures() {
    let mut engine = enabled_engine();
    engine.set_trigger_held(true);
    engine.handle_frame(&timed(1.00, 0.50, 0.50));
    engine.set_trigger_held(false);
    engine.handle_frame(&timed(2.00, 0.97, 0.20));
    let moved = engine.handle_frame(&timed(2.05, 0.97, 0.50));
    assert!(moved.actions.contains(&PadAction::VolumeUp));
}

#[test]
fn corner_double_tap_fires_default_actions() {
    let mut engine = enabled_engine();

    engine.handle_frame(&timed(1.00, 0.04, 0.96));
    engine.handle_frame(&lift(1.08));
    engine.handle_frame(&timed(1.22, 0.05, 0.95));
    let top_left = engine.handle_frame(&lift(1.30));
    assert_eq!(top_left.actions, vec![PadAction::MissionControl]);

    engine.handle_frame(&timed(2.00, 0.96, 0.96));
    engine.handle_frame(&lift(2.08));
    engine.handle_frame(&timed(2.22, 0.95, 0.95));
    let top_right = engine.handle_frame(&lift(2.30));
    assert_eq!(top_right.actions, vec![PadAction::Mute]);

    engine.handle_frame(&timed(3.00, 0.04, 0.04));
    engine.handle_frame(&lift(3.08));
    engine.handle_frame(&timed(3.22, 0.05, 0.05));
    let bottom_left = engine.handle_frame(&lift(3.30));
    assert_eq!(bottom_left.actions, vec![PadAction::LockScreen]);

    engine.handle_frame(&timed(4.00, 0.96, 0.04));
    engine.handle_frame(&lift(4.08));
    engine.handle_frame(&timed(4.22, 0.95, 0.05));
    let bottom_right = engine.handle_frame(&lift(4.30));
    assert_eq!(bottom_right.actions, vec![PadAction::Spotlight]);
}

#[test]
fn single_corner_tap_does_not_fire() {
    let mut engine = enabled_engine();
    engine.handle_frame(&timed(1.00, 0.04, 0.96));
    let lifted = engine.handle_frame(&lift(1.08));
    assert!(lifted.actions.is_empty());
}

#[test]
fn custom_corner_action_is_used() {
    let mut settings = PresetCatalog::factory_settings();
    settings.edge_gestures.enabled = true;
    settings.edge_gestures.top_right = PadAction::PlayPause;
    let mut engine = PadEngine::new(settings);
    engine.handle_frame(&timed(1.00, 0.96, 0.96));
    engine.handle_frame(&lift(1.08));
    engine.handle_frame(&timed(1.22, 0.95, 0.95));
    let fired = engine.handle_frame(&lift(1.30));
    assert_eq!(fired.actions, vec![PadAction::PlayPause]);
}

#[test]
fn paused_engine_ignores_edge_gestures() {
    let mut engine = enabled_engine();
    engine.set_paused(true);
    engine.handle_frame(&timed(1.00, 0.97, 0.20));
    let moved = engine.handle_frame(&timed(1.05, 0.97, 0.50));
    assert!(!moved.suppress_pointer);
    assert!(moved.actions.is_empty());
}

#[test]
fn narrower_edge_zone_ignores_inward_touches() {
    let mut settings = PresetCatalog::factory_settings();
    settings.edge_gestures.enabled = true;
    settings.edge_gestures.edge_width = 0.04;
    let mut engine = PadEngine::new(settings);
    engine.handle_frame(&timed(1.00, 0.93, 0.20));
    let moved = engine.handle_frame(&timed(1.05, 0.93, 0.50));
    assert!(moved.actions.is_empty());
    assert!(!moved.suppress_pointer);
}

#[test]
fn higher_sensitivity_emits_more_slider_steps() {
    let mut low = PresetCatalog::factory_settings();
    low.edge_gestures.enabled = true;
    low.edge_gestures.sensitivity = 0.5;
    let mut high = low.clone();
    high.edge_gestures.sensitivity = 2.0;

    let mut low_engine = PadEngine::new(low);
    low_engine.handle_frame(&timed(1.00, 0.97, 0.20));
    let low_move = low_engine.handle_frame(&timed(1.05, 0.97, 0.40));

    let mut high_engine = PadEngine::new(high);
    high_engine.handle_frame(&timed(1.00, 0.97, 0.20));
    let high_move = high_engine.handle_frame(&timed(1.05, 0.97, 0.40));

    assert!(high_move.actions.len() > low_move.actions.len());
}

#[test]
fn edge_hit_tester_classifies_corners_and_edges() {
    let settings = EdgeGestureSettings::default();
    assert_eq!(
        EdgeHitTester::region(PadPoint::new(0.03, 0.97), &settings),
        EdgeRegion::TopLeft
    );
    assert_eq!(
        EdgeHitTester::region(PadPoint::new(0.97, 0.50), &settings),
        EdgeRegion::Right
    );
    assert_eq!(
        EdgeHitTester::region(PadPoint::new(0.50, 0.97), &settings),
        EdgeRegion::Top
    );
    assert_eq!(
        EdgeHitTester::region(PadPoint::new(0.50, 0.50), &settings),
        EdgeRegion::None
    );
}

#[test]
fn edge_and_corner_bindings_round_trip_through_settings_json() {
    let mut settings = PresetCatalog::factory_settings();
    settings.edge_gestures.enabled = true;
    settings.edge_gestures.left = SliderBinding::Volume;
    settings.edge_gestures.right = SliderBinding::DisplayBrightness;
    settings.edge_gestures.top = SliderBinding::MediaScrub;
    settings.edge_gestures.bottom = SliderBinding::KeyboardBrightness;
    settings.edge_gestures.top_left = PadAction::Spotlight;
    settings.edge_gestures.top_right = PadAction::PlayPause;
    settings.edge_gestures.bottom_left = PadAction::ShowDesktop;
    settings.edge_gestures.bottom_right = PadAction::Screenshot;
    settings.edge_gestures.edge_width = 0.11;
    settings.edge_gestures.sensitivity = 1.75;

    let data = LayoutCodec::export_settings(&settings).unwrap();
    let json = String::from_utf8(data.clone()).unwrap();
    assert!(json.contains("\"left\""), "{json}");
    assert!(json.contains("\"right\""), "{json}");
    assert!(json.contains("\"top\""), "{json}");
    assert!(json.contains("\"bottom\""), "{json}");

    let decoded = LayoutCodec::import_settings(&data).unwrap();
    assert!(decoded.edge_gestures.enabled);
    assert_eq!(decoded.edge_gestures.left, SliderBinding::Volume);
    assert_eq!(
        decoded.edge_gestures.right,
        SliderBinding::DisplayBrightness
    );
    assert_eq!(decoded.edge_gestures.top, SliderBinding::MediaScrub);
    assert_eq!(
        decoded.edge_gestures.bottom,
        SliderBinding::KeyboardBrightness
    );
    assert_eq!(decoded.edge_gestures.top_left, PadAction::Spotlight);
    assert_eq!(decoded.edge_gestures.top_right, PadAction::PlayPause);
    assert_eq!(decoded.edge_gestures.bottom_left, PadAction::ShowDesktop);
    assert_eq!(decoded.edge_gestures.bottom_right, PadAction::Screenshot);
    assert!((decoded.edge_gestures.edge_width - 0.11).abs() < 0.0001);
    assert!((decoded.edge_gestures.sensitivity - 1.75).abs() < 0.0001);
}

#[test]
fn live_engine_uses_updated_edge_bindings_without_restart() {
    let mut settings = PresetCatalog::factory_settings();
    settings.edge_gestures.enabled = true;
    let mut engine = PadEngine::new(settings.clone());

    engine.handle_frame(&timed(1.00, 0.97, 0.20));
    let volume = engine.handle_frame(&timed(1.05, 0.97, 0.50));
    assert!(volume.actions.contains(&PadAction::VolumeUp));

    settings.edge_gestures.right = SliderBinding::DisplayBrightness;
    settings.edge_gestures.left = SliderBinding::Volume;
    settings.edge_gestures.top_left = PadAction::Mute;
    engine.update_settings(settings);

    engine.handle_frame(&lift(1.20));
    engine.handle_frame(&timed(2.00, 0.97, 0.20));
    let brightness = engine.handle_frame(&timed(2.05, 0.97, 0.50));
    assert!(brightness.actions.contains(&PadAction::BrightnessUp));
    assert!(!brightness.actions.contains(&PadAction::VolumeUp));

    engine.handle_frame(&lift(2.20));
    engine.handle_frame(&timed(3.00, 0.03, 0.70));
    let left_volume = engine.handle_frame(&timed(3.05, 0.03, 0.40));
    assert!(left_volume.actions.contains(&PadAction::VolumeDown));

    engine.handle_frame(&lift(3.20));
    engine.handle_frame(&timed(4.00, 0.04, 0.96));
    engine.handle_frame(&lift(4.08));
    engine.handle_frame(&timed(4.22, 0.05, 0.95));
    let corner = engine.handle_frame(&lift(4.30));
    assert_eq!(corner.actions, vec![PadAction::Mute]);
}

#[test]
fn enabling_edge_gestures_hot_reloads_the_live_engine() {
    let mut settings = PresetCatalog::factory_settings();
    assert!(!settings.edge_gestures.enabled);
    let mut engine = PadEngine::new(settings.clone());
    engine.handle_frame(&timed(1.00, 0.97, 0.20));
    let idle = engine.handle_frame(&timed(1.05, 0.97, 0.50));
    assert!(idle.actions.is_empty());

    settings.edge_gestures.enabled = true;
    engine.update_settings(settings);
    engine.handle_frame(&timed(2.00, 0.97, 0.20));
    let live = engine.handle_frame(&timed(2.05, 0.97, 0.50));
    assert!(live.actions.contains(&PadAction::VolumeUp));
}

#[test]
fn default_edge_bindings_route_every_always_on_action() {
    let settings = EdgeGestureSettings::default();
    assert_eq!(settings.left, SliderBinding::DisplayBrightness);
    assert_eq!(settings.right, SliderBinding::Volume);
    assert_eq!(settings.top, SliderBinding::KeyboardBrightness);
    assert_eq!(settings.bottom, SliderBinding::MediaScrub);
    assert_eq!(settings.top_left, PadAction::MissionControl);
    assert_eq!(settings.top_right, PadAction::Mute);
    assert_eq!(settings.bottom_left, PadAction::LockScreen);
    assert_eq!(settings.bottom_right, PadAction::Spotlight);

    assert_eq!(
        settings.edge_binding(EdgeRegion::Left).action_for(-1),
        PadAction::BrightnessDown
    );
    assert_eq!(
        settings.edge_binding(EdgeRegion::Right).action_for(1),
        PadAction::VolumeUp
    );
    assert_eq!(
        settings.edge_binding(EdgeRegion::Top).action_for(1),
        PadAction::KeyboardBrightnessUp
    );
    assert!(matches!(
        settings.edge_binding(EdgeRegion::Bottom).action_for(1),
        PadAction::KeyboardShortcut { key_code: 124, .. }
    ));
}

#[test]
fn light_edge_touches_still_start_a_slide() {
    let mut engine = enabled_engine();
    let mut start = TrackpadTouch::new(1, 0.97, 0.20);
    start.size = 0.03;
    let mut moved = TrackpadTouch::new(1, 0.97, 0.50);
    moved.size = 0.03;
    engine.handle_frame(&TrackpadFrame {
        timestamp: 1.00,
        touches: vec![start],
    });
    let output = engine.handle_frame(&TrackpadFrame {
        timestamp: 1.05,
        touches: vec![moved],
    });
    assert!(output.actions.contains(&PadAction::VolumeUp));
}

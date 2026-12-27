use openpad_core::{
    clamp_level, fill_ratio, level_hud_kind_for_action, level_hud_kind_for_actions,
    level_hud_kind_for_binding, level_hud_should_present, level_hud_visible_at_launch,
    right_edge_level_hud_frame, right_edge_level_hud_frame_with_size, vertical_fill_height,
    LevelHudHideTimer, LevelHudKind, LevelHudPresentation, PadAction, PadEngine, PadRect,
    SliderBinding, TrackpadFrame, TrackpadTouch, LEVEL_HUD_HEIGHT, LEVEL_HUD_HIDE_DELAY_SECS,
    LEVEL_HUD_RIGHT_INSET, LEVEL_HUD_WIDTH,
};

fn visible(x: f64, y: f64, width: f64, height: f64) -> PadRect {
    PadRect::new(x, y, width, height)
}

fn frame(x: f64, y: f64) -> TrackpadFrame {
    TrackpadFrame::new(vec![TrackpadTouch::new(1, x, y)])
}

#[test]
fn launch_and_idle_keep_the_level_hud_hidden() {
    assert!(!level_hud_visible_at_launch());
    let timer = LevelHudHideTimer::hidden_at_launch();
    assert!(!timer.is_visible());
    assert_eq!(timer.generation(), 0);

    let engine = PadEngine::default();
    assert_eq!(engine.active_level_hud(), None);
    assert_eq!(
        level_hud_should_present(engine.active_level_hud(), &[]),
        None
    );
}

#[test]
fn right_edge_frame_insets_and_centers_on_a_normal_screen() {
    let screen = visible(0.0, 0.0, 1440.0, 900.0);
    let frame = right_edge_level_hud_frame(screen);
    assert_eq!(frame.width, LEVEL_HUD_WIDTH);
    assert_eq!(frame.height, LEVEL_HUD_HEIGHT);
    assert!((frame.x - (1440.0 - LEVEL_HUD_RIGHT_INSET - LEVEL_HUD_WIDTH)).abs() < 0.001);
    assert!((frame.y - (900.0 - LEVEL_HUD_HEIGHT) / 2.0).abs() < 0.001);
    assert!(frame.x + frame.width <= screen.max_x() - LEVEL_HUD_RIGHT_INSET + 0.001);
    assert!(frame.x >= screen.min_x());
}

#[test]
fn right_edge_frame_honors_multi_monitor_visible_frame_origin() {
    let secondary = visible(1920.0, 120.0, 1280.0, 800.0);
    let frame = right_edge_level_hud_frame(secondary);
    assert!((frame.x - (1920.0 + 1280.0 - LEVEL_HUD_RIGHT_INSET - LEVEL_HUD_WIDTH)).abs() < 0.001);
    assert!((frame.y - (120.0 + (800.0 - LEVEL_HUD_HEIGHT) / 2.0)).abs() < 0.001);
    assert!(frame.x >= secondary.min_x());
    assert!(frame.max_x() <= secondary.max_x());
    assert!(frame.y >= secondary.min_y());
    assert!(frame.max_y() <= secondary.max_y());
}

#[test]
fn right_edge_frame_clamps_to_a_small_screen() {
    let tiny = visible(10.0, 20.0, 30.0, 80.0);
    let frame = right_edge_level_hud_frame(tiny);
    assert!(frame.width <= tiny.width);
    assert!(frame.height <= tiny.height);
    assert!(frame.x >= tiny.min_x());
    assert!(frame.y >= tiny.min_y());
    assert!(frame.max_x() <= tiny.max_x() + 0.001);
    assert!(frame.max_y() <= tiny.max_y() + 0.001);
}

#[test]
fn right_edge_frame_clamps_an_oversized_inset() {
    let screen = visible(0.0, 0.0, 50.0, 200.0);
    let frame = right_edge_level_hud_frame_with_size(screen, 42.0, 158.0, 40.0);
    assert!(frame.x >= 0.0);
    assert!(frame.max_x() <= 50.0 + 0.001);
    assert_eq!(frame.width, 42.0);
}

#[test]
fn fill_ratio_clamps_out_of_range_levels_and_mute() {
    assert_eq!(clamp_level(-0.4), 0.0);
    assert_eq!(clamp_level(0.0), 0.0);
    assert_eq!(clamp_level(0.5), 0.5);
    assert_eq!(clamp_level(1.0), 1.0);
    assert_eq!(clamp_level(1.7), 1.0);
    assert_eq!(clamp_level(f64::NAN), 0.0);

    assert_eq!(fill_ratio(-1.0, false), 0.0);
    assert_eq!(fill_ratio(0.0, false), 0.0);
    assert_eq!(fill_ratio(0.5, false), 0.5);
    assert_eq!(fill_ratio(1.0, false), 1.0);
    assert_eq!(fill_ratio(2.0, false), 1.0);
    assert_eq!(fill_ratio(0.8, true), 0.0);

    assert_eq!(vertical_fill_height(-0.2, 100.0, false), 0.0);
    assert_eq!(vertical_fill_height(0.0, 100.0, false), 0.0);
    assert_eq!(vertical_fill_height(0.5, 100.0, false), 50.0);
    assert_eq!(vertical_fill_height(1.0, 100.0, false), 100.0);
    assert_eq!(vertical_fill_height(1.4, 100.0, false), 100.0);
    assert_eq!(vertical_fill_height(0.9, 100.0, true), 0.0);
}

#[test]
fn muted_volume_uses_the_slash_symbol_and_empty_fill() {
    let muted = LevelHudPresentation::new(LevelHudKind::Volume, 0.7, true);
    assert_eq!(muted.fill_ratio(), 0.0);
    assert_eq!(muted.symbol_name(), "speaker.slash.fill");

    let audible = LevelHudPresentation::new(LevelHudKind::Volume, 0.7, false);
    assert_eq!(audible.fill_ratio(), 0.7);
    assert_eq!(audible.symbol_name(), "speaker.wave.2.fill");

    let brightness = LevelHudPresentation::new(LevelHudKind::Brightness, 0.3, true);
    assert_eq!(brightness.fill_ratio(), 0.3);
    assert_eq!(brightness.symbol_name(), "sun.max.fill");
}

#[test]
fn hide_timer_generation_ignores_stale_callbacks() {
    let mut timer = LevelHudHideTimer::hidden_at_launch();
    let first = timer.note_adjustment();
    let second = timer.note_adjustment();
    let third = timer.note_adjustment();
    assert!(timer.is_visible());
    assert_ne!(first, second);
    assert_ne!(second, third);
    assert!(!timer.hide_if_current(first));
    assert!(timer.is_visible());
    assert!(!timer.hide_if_current(second));
    assert!(timer.is_visible());
    assert!(timer.should_hide(third));
    assert!(timer.hide_if_current(third));
    assert!(!timer.is_visible());
    assert!(!timer.hide_if_current(third));
}

#[test]
fn engaged_slider_invalidates_the_previous_hide_token() {
    let mut timer = LevelHudHideTimer::hidden_at_launch();
    let shown = timer.note_adjustment();
    let still_held = timer.note_engaged();
    assert!(timer.is_visible());
    assert!(!timer.hide_if_current(shown));
    assert!(timer.hide_if_current(still_held));
}

#[test]
fn hide_delay_is_under_one_second() {
    const {
        assert!(LEVEL_HUD_HIDE_DELAY_SECS > 0.6);
        assert!(LEVEL_HUD_HIDE_DELAY_SECS < 1.2);
    }
}

#[test]
fn only_volume_and_display_brightness_own_the_level_hud() {
    assert_eq!(
        level_hud_kind_for_binding(&SliderBinding::Volume),
        Some(LevelHudKind::Volume)
    );
    assert_eq!(
        level_hud_kind_for_binding(&SliderBinding::DisplayBrightness),
        Some(LevelHudKind::Brightness)
    );
    assert_eq!(level_hud_kind_for_binding(&SliderBinding::Scroll), None);
    assert_eq!(
        level_hud_kind_for_binding(&SliderBinding::KeyboardBrightness),
        None
    );
    assert_eq!(
        level_hud_kind_for_action(&PadAction::Mute),
        Some(LevelHudKind::Volume)
    );
    assert_eq!(
        level_hud_kind_for_actions(&[PadAction::PlayPause, PadAction::VolumeUp]),
        Some(LevelHudKind::Volume)
    );
    assert_eq!(
        level_hud_kind_for_actions(&[PadAction::PlayPause, PadAction::Copy]),
        None
    );
}

#[test]
fn hold_to_pad_volume_and_brightness_engage_the_level_hud() {
    let mut engine = PadEngine::default();
    engine.set_trigger_held(true);
    assert_eq!(engine.active_level_hud(), None);

    engine.handle_frame(&frame(0.97, 0.40));
    assert_eq!(engine.active_level_hud(), Some(LevelHudKind::Volume));

    engine.handle_frame(&TrackpadFrame::new(vec![]));
    assert_eq!(engine.active_level_hud(), None);

    engine.handle_frame(&frame(0.03, 0.55));
    assert_eq!(engine.active_level_hud(), Some(LevelHudKind::Brightness));
}

#[test]
fn draw_buttons_and_scroll_do_not_engage_the_level_hud() {
    let mut engine = PadEngine::default();
    engine.set_trigger_held(true);

    engine.handle_frame(&frame(0.50, 0.50));
    assert_eq!(engine.active_level_hud(), None);

    engine.handle_frame(&TrackpadFrame::new(vec![]));
    engine.handle_frame(&frame(0.50, 0.95));
    assert_eq!(engine.active_level_hud(), None);

    let mut settings = engine.settings.clone();
    let layout_id = settings.default_layout_id;
    if let Some(layout) = settings
        .layouts
        .iter_mut()
        .find(|layout| layout.id == layout_id)
    {
        layout.bottom_slider.binding = SliderBinding::Scroll;
        layout.zones.bottom_edge = true;
    }
    engine.update_settings(settings);
    engine.set_trigger_held(true);
    engine.handle_frame(&frame(0.50, 0.02));
    assert_eq!(engine.active_level_hud(), None);
}

#[test]
fn always_on_edge_slides_engage_volume_and_brightness_only_while_sliding() {
    let mut settings = openpad_core::PresetCatalog::factory_settings();
    settings.edge_gestures.enabled = true;
    let mut engine = PadEngine::new(settings);
    assert_eq!(engine.active_level_hud(), None);

    engine.handle_frame(&TrackpadFrame {
        timestamp: 1.00,
        touches: vec![TrackpadTouch::new(1, 0.97, 0.20)],
    });
    engine.handle_frame(&TrackpadFrame {
        timestamp: 1.05,
        touches: vec![TrackpadTouch::new(1, 0.97, 0.45)],
    });
    assert_eq!(engine.active_level_hud(), Some(LevelHudKind::Volume));

    engine.handle_frame(&TrackpadFrame {
        timestamp: 1.10,
        touches: vec![],
    });
    assert_eq!(engine.active_level_hud(), None);

    engine.handle_frame(&TrackpadFrame {
        timestamp: 2.00,
        touches: vec![TrackpadTouch::new(1, 0.03, 0.70)],
    });
    engine.handle_frame(&TrackpadFrame {
        timestamp: 2.05,
        touches: vec![TrackpadTouch::new(1, 0.03, 0.40)],
    });
    assert_eq!(engine.active_level_hud(), Some(LevelHudKind::Brightness));
}

#[test]
fn unrelated_idle_pad_hold_does_not_present_the_level_hud() {
    let mut engine = PadEngine::default();
    let held = engine.set_trigger_held(true);
    assert!(held.hud.is_visible);
    assert_eq!(engine.active_level_hud(), None);
    assert_eq!(
        level_hud_should_present(engine.active_level_hud(), &held.actions),
        None
    );
}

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

fn scroll_pixels(actions: &[PadAction]) -> (f64, f64) {
    actions
        .iter()
        .fold((0.0, 0.0), |(dx, dy), action| match action {
            PadAction::Scroll { dx: x, dy: y } => (dx + x, dy + y),
            _ => (dx, dy),
        })
}

fn pad_scroll_engine(invert: bool, step_size: f64) -> PadEngine {
    let mut settings = PresetCatalog::factory_settings();
    settings.layouts[0].right_slider.binding = SliderBinding::Scroll;
    settings.layouts[0].right_slider.configuration = SliderConfiguration::new(step_size, invert);
    settings.default_layout_id = settings.layouts[0].id;
    PadEngine::new(settings)
}

fn edge_scroll_engine(sensitivity: f64) -> PadEngine {
    let mut settings = PresetCatalog::factory_settings();
    settings.edge_gestures.enabled = true;
    settings.edge_gestures.right = SliderBinding::Scroll;
    settings.edge_gestures.sensitivity = sensitivity;
    PadEngine::new(settings)
}

#[test]
fn scroll_engine_accumulates_unbounded_relative_travel() {
    let mut scroll = ScrollEngine::new(false, 1.0, true);
    scroll.begin(0.20, 1.00);
    let mut total = 0.0;
    let mut axis = 0.20;
    for step in 1..=12 {
        axis += 0.10;
        let tick = scroll.update(axis, 1.00 + step as f64 * 0.01);
        total += tick.dy;
        assert_eq!(tick.dx, 0.0);
    }
    assert!(
        total > ScrollEngine::PIXELS_PER_UNIT * 1.1,
        "scroll must keep accumulating past one full edge, got {total}"
    );
    assert!(scroll.is_active());
}

#[test]
fn scroll_engine_edge_hold_keeps_ticking_at_the_end_zone() {
    let mut scroll = ScrollEngine::new(false, 1.0, true);
    scroll.begin(0.50, 1.00);
    scroll.update(0.92, 1.02);
    let first = scroll.update(0.92, 1.04);
    let second = scroll.update(0.92, 1.06);
    let third = scroll.update(0.92, 1.08);
    assert!(
        first.dy > 0.0,
        "holding at the top end zone should keep scrolling up"
    );
    assert!(second.dy > 0.0);
    assert!(third.dy > 0.0);
    assert!((first.dy - second.dy).abs() < 0.001);
    assert!((second.dy - third.dy).abs() < 0.001);
}

#[test]
fn scroll_engine_center_hold_does_not_auto_scroll() {
    let mut scroll = ScrollEngine::new(false, 1.0, true);
    scroll.begin(0.50, 1.00);
    let held = scroll.update(0.50, 1.05);
    assert_eq!(held.dx, 0.0);
    assert_eq!(held.dy, 0.0);
}

#[test]
fn scroll_engine_stops_immediately_when_ended() {
    let mut scroll = ScrollEngine::new(false, 1.0, true);
    scroll.begin(0.40, 1.00);
    let moved = scroll.update(0.70, 1.02);
    assert!(moved.dy > 0.0);
    scroll.end();
    assert!(!scroll.is_active());
    let after = scroll.update(0.95, 1.20);
    assert_eq!(after.dx, 0.0);
    assert_eq!(after.dy, 0.0);
}

#[test]
fn scroll_engine_invert_flips_direction() {
    let mut normal = ScrollEngine::new(false, 1.0, true);
    normal.begin(0.30, 1.00);
    let up = normal.update(0.55, 1.02);

    let mut inverted = ScrollEngine::new(true, 1.0, true);
    inverted.begin(0.30, 1.00);
    let flipped = inverted.update(0.55, 1.02);

    assert!(up.dy > 0.0);
    assert!(flipped.dy < 0.0);
    assert!((up.dy + flipped.dy).abs() < 0.001);
}

#[test]
fn scroll_engine_sensitivity_scales_pixels_and_hold_rate() {
    let mut low = ScrollEngine::new(false, 0.5, true);
    low.begin(0.20, 1.00);
    let low_move = low.update(0.40, 1.02);
    low.update(0.95, 1.04);
    let low_hold = low.update(0.95, 1.06);

    let mut high = ScrollEngine::new(false, 2.0, true);
    high.begin(0.20, 1.00);
    let high_move = high.update(0.40, 1.02);
    high.update(0.95, 1.04);
    let high_hold = high.update(0.95, 1.06);

    assert!(high_move.dy > low_move.dy * 3.0);
    assert!(high_hold.dy > low_hold.dy * 3.0);
}

#[test]
fn horizontal_scroll_uses_the_x_axis() {
    let mut scroll = ScrollEngine::new(false, 1.0, false);
    scroll.begin(0.20, 1.00);
    let moved = scroll.update(0.50, 1.02);
    assert!(moved.dx > 0.0);
    assert_eq!(moved.dy, 0.0);
    let held = scroll.update(0.96, 1.10);
    assert!(held.dx > 0.0);
}

#[test]
fn pad_scroll_is_unbounded_and_uses_pixel_deltas() {
    let mut engine = pad_scroll_engine(false, 0.04);
    engine.set_trigger_held(true);
    engine.handle_frame(&timed(1.00, 0.97, 0.20));
    let mut total_dy = 0.0;
    let mut y = 0.20;
    for step in 1..=10 {
        y = (y + 0.09_f64).min(0.80);
        let output = engine.handle_frame(&timed(1.00 + step as f64 * 0.02, 0.97, y));
        let (_, dy) = scroll_pixels(&output.actions);
        total_dy += dy;
        assert!(
            output
                .actions
                .iter()
                .all(|action| matches!(action, PadAction::Scroll { .. })),
            "scroll binding should emit pixel scroll events, got {:?}",
            output.actions
        );
    }
    assert!(
        total_dy > ScrollEngine::PIXELS_PER_UNIT * 0.5,
        "pad scroll should travel with the finger without a 0-1 ceiling, got {total_dy}"
    );
}

#[test]
fn pad_scroll_edge_hold_continues_without_lifting() {
    let mut engine = pad_scroll_engine(false, 0.04);
    engine.set_trigger_held(true);
    engine.handle_frame(&timed(1.00, 0.97, 0.40));
    engine.handle_frame(&timed(1.04, 0.97, 0.80));
    let hold_a = engine.handle_frame(&timed(1.08, 0.97, 0.80));
    let hold_b = engine.handle_frame(&timed(1.12, 0.97, 0.80));
    let (_, dy_a) = scroll_pixels(&hold_a.actions);
    let (_, dy_b) = scroll_pixels(&hold_b.actions);
    assert!(
        dy_a > 0.0,
        "holding at the top of the pad edge should keep scrolling"
    );
    assert!(dy_b > 0.0);
}

#[test]
fn pad_scroll_stops_the_instant_the_finger_lifts() {
    let mut engine = pad_scroll_engine(false, 0.04);
    engine.set_trigger_held(true);
    engine.handle_frame(&timed(1.00, 0.97, 0.40));
    engine.handle_frame(&timed(1.04, 0.97, 0.80));
    let holding = engine.handle_frame(&timed(1.08, 0.97, 0.80));
    assert!(scroll_pixels(&holding.actions).1 > 0.0);

    let lifted = engine.handle_frame(&lift(1.10));
    assert!(lifted.actions.is_empty());
    assert!(!lifted.suppress_pointer);

    let idle = engine.handle_frame(&lift(1.20));
    assert!(idle.actions.is_empty());
}

#[test]
fn pad_scroll_respects_invert_and_step_size_sensitivity() {
    let mut normal = pad_scroll_engine(false, 0.04);
    normal.set_trigger_held(true);
    normal.handle_frame(&timed(1.00, 0.97, 0.20));
    let up = normal.handle_frame(&timed(1.04, 0.97, 0.50));
    assert!(scroll_pixels(&up.actions).1 > 0.0);

    let mut inverted = pad_scroll_engine(true, 0.04);
    inverted.set_trigger_held(true);
    inverted.handle_frame(&timed(1.00, 0.97, 0.20));
    let down = inverted.handle_frame(&timed(1.04, 0.97, 0.50));
    assert!(scroll_pixels(&down.actions).1 < 0.0);

    let mut coarse = pad_scroll_engine(false, 0.08);
    coarse.set_trigger_held(true);
    coarse.handle_frame(&timed(1.00, 0.97, 0.20));
    let slow = coarse.handle_frame(&timed(1.04, 0.97, 0.50));

    let mut fine = pad_scroll_engine(false, 0.02);
    fine.set_trigger_held(true);
    fine.handle_frame(&timed(1.00, 0.97, 0.20));
    let fast = fine.handle_frame(&timed(1.04, 0.97, 0.50));

    assert!(scroll_pixels(&fast.actions).1 > scroll_pixels(&slow.actions).1);
}

#[test]
fn pad_scroll_stops_when_the_finger_leaves_the_edge_zone() {
    let mut engine = pad_scroll_engine(false, 0.04);
    engine.set_trigger_held(true);
    engine.handle_frame(&timed(1.00, 0.97, 0.40));
    engine.handle_frame(&timed(1.04, 0.97, 0.80));
    let left_edge = engine.handle_frame(&timed(1.08, 0.50, 0.80));
    assert!(
        left_edge.actions.is_empty(),
        "leaving the scroll edge should stop auto-scroll, got {:?}",
        left_edge.actions
    );
}

#[test]
fn always_on_edge_scroll_is_unbounded_and_holds_at_the_end() {
    let mut engine = edge_scroll_engine(1.0);
    engine.handle_frame(&timed(1.00, 0.97, 0.20));
    let started = engine.handle_frame(&timed(1.04, 0.97, 0.40));
    assert!(started.suppress_pointer);
    assert!(scroll_pixels(&started.actions).1 > 0.0);

    let mut y = 0.40;
    let mut total = scroll_pixels(&started.actions).1;
    for step in 1..=8 {
        y = (y + 0.07_f64).min(0.84);
        let output = engine.handle_frame(&timed(1.04 + step as f64 * 0.02, 0.97, y));
        total += scroll_pixels(&output.actions).1;
    }
    assert!(total > ScrollEngine::PIXELS_PER_UNIT * 0.6);

    let hold_a = engine.handle_frame(&timed(1.30, 0.97, 0.84));
    let hold_b = engine.handle_frame(&timed(1.34, 0.97, 0.84));
    assert!(scroll_pixels(&hold_a.actions).1 > 0.0);
    assert!(scroll_pixels(&hold_b.actions).1 > 0.0);
}

#[test]
fn always_on_edge_scroll_stops_on_lift_and_when_leaving_the_edge() {
    let mut engine = edge_scroll_engine(1.0);
    engine.handle_frame(&timed(1.00, 0.97, 0.20));
    engine.handle_frame(&timed(1.04, 0.97, 0.50));
    engine.handle_frame(&timed(1.08, 0.97, 0.84));
    let holding = engine.handle_frame(&timed(1.12, 0.97, 0.84));
    assert!(scroll_pixels(&holding.actions).1 > 0.0);

    let lifted = engine.handle_frame(&lift(1.14));
    assert!(lifted.actions.is_empty());
    assert!(!lifted.suppress_pointer);

    engine.handle_frame(&timed(2.00, 0.97, 0.20));
    engine.handle_frame(&timed(2.04, 0.97, 0.50));
    engine.handle_frame(&timed(2.08, 0.97, 0.84));
    let inward = engine.handle_frame(&timed(2.12, 0.50, 0.84));
    assert!(
        inward.actions.is_empty(),
        "leaving the always-on scroll edge should stop scrolling, got {:?}",
        inward.actions
    );
}

#[test]
fn always_on_edge_scroll_scales_with_sensitivity() {
    let mut low = edge_scroll_engine(0.5);
    low.handle_frame(&timed(1.00, 0.97, 0.20));
    let low_move = low.handle_frame(&timed(1.04, 0.97, 0.50));

    let mut high = edge_scroll_engine(2.0);
    high.handle_frame(&timed(1.00, 0.97, 0.20));
    let high_move = high.handle_frame(&timed(1.04, 0.97, 0.50));

    assert!(scroll_pixels(&high_move.actions).1 > scroll_pixels(&low_move.actions).1);
}

#[test]
fn idle_frames_emit_no_scroll_and_do_not_keep_a_session() {
    let mut engine = pad_scroll_engine(false, 0.04);
    engine.set_trigger_held(true);
    engine.handle_frame(&timed(1.00, 0.97, 0.40));
    engine.handle_frame(&timed(1.04, 0.97, 0.80));
    engine.handle_frame(&lift(1.06));
    for step in 0..16 {
        let idle = engine.handle_frame(&lift(1.10 + step as f64 * 0.05));
        assert!(idle.actions.is_empty());
        assert!(!idle.suppress_pointer);
    }
}

#[test]
fn volume_sliders_stay_clamped_and_quantized() {
    let mut engine = PadEngine::default();
    engine.set_trigger_held(true);
    engine.handle_frame(&timed(1.00, 0.97, 0.20));
    let moved = engine.handle_frame(&timed(1.04, 0.97, 0.45));
    assert!(moved.actions.contains(&PadAction::VolumeUp));
    assert!(moved
        .actions
        .iter()
        .all(|action| !matches!(action, PadAction::Scroll { .. })));
}

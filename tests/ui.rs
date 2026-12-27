use openpad_core::{
    edge_slider_label, next_slider_binding, pad_status_title, permission_pill, EdgeGestureSettings,
    EdgeHitTester, EdgeRegion, PadPoint, PadRect, SettingsPane, SliderBinding, TrackpadDiagram,
    OPENSUITE_CONFIG_DISPLAY,
};

#[test]
fn settings_use_three_zero_scroll_panes() {
    assert_eq!(SettingsPane::ALL.len(), 3);
    assert_eq!(SettingsPane::ALL[0].title(), "Draw");
    assert_eq!(SettingsPane::ALL[1].title(), "Trackpad");
    assert_eq!(SettingsPane::ALL[2].title(), "Settings");
    assert_eq!(SettingsPane::Draw.symbol(), "hand.draw");
    assert_eq!(
        SettingsPane::Trackpad.symbol(),
        "rectangle.and.hand.point.up.left"
    );
    assert_eq!(SettingsPane::Settings.symbol(), "gearshape");
}

#[test]
fn pad_status_prefers_paused_then_active_then_idle() {
    assert_eq!(pad_status_title(true, true), "Paused");
    assert_eq!(pad_status_title(true, false), "Paused");
    assert_eq!(pad_status_title(false, true), "Active");
    assert_eq!(pad_status_title(false, false), "Idle");
}

#[test]
fn permission_pill_is_granted_or_needs_permission() {
    let granted = permission_pill(true);
    assert_eq!(granted.label, "Granted");
    assert!(granted.granted);

    let missing = permission_pill(false);
    assert_eq!(missing.label, "Needs Permission");
    assert!(!missing.granted);
}

#[test]
fn opensuite_config_path_is_the_shared_display_path() {
    assert_eq!(OPENSUITE_CONFIG_DISPLAY, "~/.config/opensuite/config.json");
}

#[test]
fn trackpad_diagram_hit_testing_matches_edge_engine() {
    let settings = EdgeGestureSettings::default();
    let diagram = TrackpadDiagram::new(PadRect::new(20.0, 30.0, 280.0, 190.0), settings.clone());

    let samples = [
        (0.02, 0.50),
        (0.98, 0.50),
        (0.50, 0.98),
        (0.50, 0.02),
        (0.03, 0.97),
        (0.97, 0.97),
        (0.03, 0.03),
        (0.97, 0.03),
        (0.50, 0.50),
    ];

    for (x, y) in samples {
        let view = diagram.pad_to_view(PadPoint::new(x, y));
        let hit = diagram.region_at_view_point(view.0, view.1);
        let expected = EdgeHitTester::region(PadPoint::new(x, y), &settings);
        assert_eq!(hit, expected, "point ({x}, {y})");
    }
}

#[test]
fn clicking_outside_the_trackpad_silhouette_selects_nothing() {
    let diagram = TrackpadDiagram::new(
        PadRect::new(40.0, 40.0, 240.0, 160.0),
        EdgeGestureSettings::default(),
    );
    assert_eq!(diagram.region_at_view_point(10.0, 10.0), EdgeRegion::None);
    assert_eq!(diagram.region_at_view_point(400.0, 400.0), EdgeRegion::None);
}

#[test]
fn selected_edge_and_corner_rects_stay_inside_the_pad() {
    let settings = EdgeGestureSettings::default();
    let pad = PadRect::new(16.0, 16.0, 300.0, 200.0);
    let diagram = TrackpadDiagram::new(pad, settings);

    for region in [
        EdgeRegion::Left,
        EdgeRegion::Right,
        EdgeRegion::Top,
        EdgeRegion::Bottom,
        EdgeRegion::TopLeft,
        EdgeRegion::TopRight,
        EdgeRegion::BottomLeft,
        EdgeRegion::BottomRight,
    ] {
        let rect = diagram.region_rect(region);
        assert!(rect.width > 0.0 && rect.height > 0.0, "{region:?}");
        assert!(rect.x >= pad.x - 0.01, "{region:?}");
        assert!(rect.y >= pad.y - 0.01, "{region:?}");
        assert!(
            rect.x + rect.width <= pad.x + pad.width + 0.01,
            "{region:?}"
        );
        assert!(
            rect.y + rect.height <= pad.y + pad.height + 0.01,
            "{region:?}"
        );
    }
}

#[test]
fn brink_edge_labels_match_the_always_on_sliders() {
    assert_eq!(edge_slider_label(EdgeRegion::Left), "Display Brightness");
    assert_eq!(edge_slider_label(EdgeRegion::Right), "Volume");
    assert_eq!(edge_slider_label(EdgeRegion::Top), "Keyboard Brightness");
    assert_eq!(edge_slider_label(EdgeRegion::Bottom), "Media Scrub");
}

#[test]
fn slider_bindings_cycle_through_every_standard_action() {
    let mut binding = SliderBinding::None;
    let mut seen = Vec::new();
    for _ in 0..12 {
        binding = next_slider_binding(&binding);
        seen.push(binding.display_name());
    }
    assert!(seen.contains(&"Volume"));
    assert!(seen.contains(&"Display Brightness"));
    assert!(seen.contains(&"Keyboard Brightness"));
    assert!(seen.contains(&"Media Scrub"));
    assert_eq!(
        next_slider_binding(&SliderBinding::MediaScrub),
        SliderBinding::None
    );
}

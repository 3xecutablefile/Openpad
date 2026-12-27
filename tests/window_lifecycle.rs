use openpad_core::{
    accessibility_notification_should_refresh_window, retained_handle_survives_close,
    should_refresh_visible_window, StoredWindowPhase, APPKIT_NSWINDOW_RELEASED_WHEN_CLOSED_DEFAULT,
    APPKIT_PANEL_RELEASED_WHEN_CLOSED_DEFAULT, RETAINED_WINDOW_RELEASED_WHEN_CLOSED,
};

#[test]
fn retained_windows_must_disable_appkit_release_on_close() {
    const {
        assert!(APPKIT_NSWINDOW_RELEASED_WHEN_CLOSED_DEFAULT);
        assert!(!APPKIT_PANEL_RELEASED_WHEN_CLOSED_DEFAULT);
        assert!(!RETAINED_WINDOW_RELEASED_WHEN_CLOSED);
    }
    assert!(retained_handle_survives_close(
        RETAINED_WINDOW_RELEASED_WHEN_CLOSED
    ));
    assert!(!retained_handle_survives_close(
        APPKIT_NSWINDOW_RELEASED_WHEN_CLOSED_DEFAULT
    ));
}

#[test]
fn closing_with_appkit_default_leaves_a_dangling_handle() {
    let phase = StoredWindowPhase::Absent
        .after_open()
        .after_close(APPKIT_NSWINDOW_RELEASED_WHEN_CLOSED_DEFAULT);
    assert_eq!(phase, StoredWindowPhase::ClosedReleased);
    assert!(!phase.can_message());
    assert!(!phase.should_refresh());
    assert!(phase.needs_recreate_on_show());
}

#[test]
fn closing_a_retained_window_keeps_the_handle_safe_to_message() {
    let phase = StoredWindowPhase::Absent
        .after_open()
        .after_close(RETAINED_WINDOW_RELEASED_WHEN_CLOSED);
    assert_eq!(phase, StoredWindowPhase::ClosedRetained);
    assert!(phase.can_message());
    assert!(!phase.should_refresh());
    assert!(!phase.needs_recreate_on_show());
}

#[test]
fn accessibility_notification_skips_missing_and_closed_windows() {
    assert!(!accessibility_notification_should_refresh_window(
        false, false
    ));
    assert!(!accessibility_notification_should_refresh_window(
        false, true
    ));
    assert!(!accessibility_notification_should_refresh_window(
        true, false
    ));
    assert!(accessibility_notification_should_refresh_window(true, true));
    assert!(!should_refresh_visible_window(false, false));
    assert!(should_refresh_visible_window(true, true));
}

#[test]
fn repeated_accessibility_notifications_after_close_never_refresh() {
    let mut phase = StoredWindowPhase::Absent.after_open();
    assert!(phase.should_refresh());

    phase = phase.after_close(RETAINED_WINDOW_RELEASED_WHEN_CLOSED);
    for _ in 0..8 {
        assert!(phase.can_message());
        assert!(!phase.should_refresh());
        assert!(!accessibility_notification_should_refresh_window(
            true,
            phase.should_refresh()
        ));
    }

    phase = phase.after_open();
    assert_eq!(phase, StoredWindowPhase::Visible);
    assert!(phase.should_refresh());
}

#[test]
fn permission_notification_before_the_settings_window_exists_is_a_no_op() {
    let phase = StoredWindowPhase::Absent;
    assert!(!phase.can_message());
    assert!(!phase.should_refresh());
    assert!(phase.needs_recreate_on_show());
    assert!(!accessibility_notification_should_refresh_window(
        false,
        phase.should_refresh()
    ));
}

#[test]
fn crash_sequence_close_then_accessibility_notification_must_not_message_released_window() {
    // OpenPad 0.4.3: user opens settings, closes the window, then toggles
    // Accessibility in System Settings. The distributed notification called
    // isVisible on the NSWindow AppKit had already released.
    let buggy = StoredWindowPhase::Absent
        .after_open()
        .after_close(APPKIT_NSWINDOW_RELEASED_WHEN_CLOSED_DEFAULT);
    assert_eq!(buggy, StoredWindowPhase::ClosedReleased);
    assert!(
        !buggy.can_message(),
        "a released window must never receive isVisible"
    );

    let fixed = StoredWindowPhase::Absent
        .after_open()
        .after_close(RETAINED_WINDOW_RELEASED_WHEN_CLOSED);
    assert!(fixed.can_message());
    assert!(!fixed.should_refresh());
}

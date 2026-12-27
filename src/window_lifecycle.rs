//! Lifecycle rules for AppKit windows that OpenPad stores after creation.
//!
//! `NSWindow` defaults to `isReleasedWhenClosed = true`. OpenPad keeps
//! `Retained<NSWindow>` / `Retained<NSPanel>` handles, so every stored window
//! must opt out of that extra release. Notification callbacks may query a
//! window only while that handle still owns a live object.

/// AppKit's default for a programmatically created `NSWindow`.
pub const APPKIT_NSWINDOW_RELEASED_WHEN_CLOSED_DEFAULT: bool = true;

/// AppKit's default for `NSPanel`. OpenPad still sets the flag explicitly.
pub const APPKIT_PANEL_RELEASED_WHEN_CLOSED_DEFAULT: bool = false;

/// Value OpenPad must apply to every `NSWindow` / `NSPanel` it retains.
pub const RETAINED_WINDOW_RELEASED_WHEN_CLOSED: bool = false;

/// Phase of a settings or overlay window handle stored by OpenPad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoredWindowPhase {
    /// The window has never been created, or the handle was cleared.
    Absent,
    /// The window exists and is on screen.
    Visible,
    /// The window was closed and the retained handle is still valid.
    ClosedRetained,
    /// The window was closed with AppKit's default release-on-close behavior.
    /// Messaging this handle is a use-after-free.
    ClosedReleased,
}

impl StoredWindowPhase {
    pub fn after_open(self) -> Self {
        Self::Visible
    }

    pub fn after_close(self, released_when_closed: bool) -> Self {
        match self {
            Self::Absent => Self::Absent,
            _ if released_when_closed => Self::ClosedReleased,
            _ => Self::ClosedRetained,
        }
    }

    /// Whether it is safe to send Objective-C messages such as `isVisible`.
    pub fn can_message(self) -> bool {
        matches!(self, Self::Visible | Self::ClosedRetained)
    }

    /// Whether a settings refresh should rebuild the window contents.
    pub fn should_refresh(self) -> bool {
        matches!(self, Self::Visible)
    }

    /// Whether `show()` must allocate a new window instead of reusing the handle.
    pub fn needs_recreate_on_show(self) -> bool {
        matches!(self, Self::Absent | Self::ClosedReleased)
    }
}

/// Refresh and permission-notification callbacks may rebuild only a live, visible window.
pub fn should_refresh_visible_window(has_handle: bool, is_visible: bool) -> bool {
    has_handle && is_visible
}

/// `com.apple.accessibility.api` may fire with no window, a closed window, or repeatedly.
pub fn accessibility_notification_should_refresh_window(
    has_handle: bool,
    is_visible: bool,
) -> bool {
    should_refresh_visible_window(has_handle, is_visible)
}

/// A retained handle remains messageable after close only when release-on-close is off.
pub fn retained_handle_survives_close(released_when_closed: bool) -> bool {
    !released_when_closed
}

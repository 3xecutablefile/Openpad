/// Testable cursor-freeze state machine. The macOS runtime applies the
/// decisions with `CGAssociateMouseAndMouseCursorPosition` and event taps.
#[derive(Clone, Debug, Default)]
pub struct CursorFreezeLogic {
    frozen: bool,
    saved_location: Option<(f64, f64)>,
}

impl CursorFreezeLogic {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_frozen(&self) -> bool {
        self.frozen
    }

    pub fn saved_location(&self) -> Option<(f64, f64)> {
        self.saved_location
    }

    /// Capture the current pointer and enter the frozen state.
    /// Re-freezing while already frozen keeps the original anchor.
    pub fn freeze(&mut self, current: (f64, f64)) -> (f64, f64) {
        if self.frozen {
            return self.saved_location.unwrap_or(current);
        }
        self.saved_location = Some(current);
        self.frozen = true;
        current
    }

    /// Re-assert the freeze so the pointer stays on the saved anchor.
    pub fn pin(&self) -> Option<(f64, f64)> {
        if self.frozen {
            self.saved_location
        } else {
            None
        }
    }

    /// Leave the frozen state and return the anchor that should be restored.
    pub fn restore(&mut self) -> Option<(f64, f64)> {
        let saved = if self.frozen {
            self.saved_location
        } else {
            None
        };
        self.saved_location = None;
        self.frozen = false;
        saved
    }
}

/// Preferred event-tap locations, HID first, then session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventTapPreference {
    Hid,
    Session,
}

impl EventTapPreference {
    pub const ORDER: [EventTapPreference; 2] = [Self::Hid, Self::Session];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerDecision {
    PassThrough,
    SuppressAndPin,
    Suppress,
}

impl PointerDecision {
    /// Idle path: never suppress or pin when the pad is inactive.
    pub fn decide(pad_active: bool, freeze_cursor: bool, engine_suppress: bool) -> Self {
        if !pad_active {
            return Self::PassThrough;
        }
        if freeze_cursor {
            return Self::SuppressAndPin;
        }
        if engine_suppress {
            return Self::Suppress;
        }
        Self::PassThrough
    }
}

/// Cheap idle check used by the event-tap and multitouch callbacks.
pub fn pad_is_engaged(trigger_held: bool, paused: bool) -> bool {
    trigger_held && !paused
}

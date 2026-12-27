//! Hardware-independent OpenPad engine: zones, sliders, shapes, presets, JSON.

pub mod action;
pub mod binding;
pub mod button_row;
pub mod codec;
pub mod cursor_freeze;
pub mod edge;
pub mod engine;
pub mod geometry;
pub mod gui_support;
pub mod hud;
pub mod layout;
pub mod level_hud;
pub mod modifier;
pub mod opensuite;
pub mod panic_log;
pub mod presets;
pub mod scroll;
pub mod shape;
pub mod slider;
pub mod trackpad;
pub mod ui;
pub mod unistroke;
pub mod update;
pub mod window_lifecycle;
pub mod zone;

pub use action::{ActionCatalog, ActionCatalogItem, ActionCategory, PadAction, ShortcutModifiers};
pub use binding::{SliderBinding, SliderEdge};
pub use button_row::{ButtonRow, PadButton};
pub use codec::{ConfigArchiveError, LayoutCodec};
pub use cursor_freeze::{CursorFreezeLogic, EventTapPreference, PointerDecision};
pub use edge::{
    next_corner_action, EdgeCornerEngine, EdgeEngineOutput, EdgeGestureSettings, EdgeHitTester,
    EdgeRegion,
};
pub use engine::{PadEngine, PadEngineOutput};
pub use geometry::{GeometryMath, PadPoint, PadRect};
pub use gui_support::{
    ActivityKind, ActivityLog, ActivityLogEntry, CloseWindowBehavior, ConfigArchive, CustomPreset,
    CustomPresetLibrary, ShortcutFormatting, TriggerGate, TriggerMode, URLValidation,
};
pub use hud::HUDState;
pub use layout::{AppLayoutRule, AppSettings, HUDMode, HUDPosition, PadLayout, SliderSlot};
pub use level_hud::{
    clamp_level, fill_ratio, level_hud_kind_for_action, level_hud_kind_for_actions,
    level_hud_kind_for_binding, level_hud_should_present, level_hud_visible_at_launch,
    right_edge_level_hud_frame, right_edge_level_hud_frame_with_size, vertical_fill_height,
    LevelHudHideTimer, LevelHudKind, LevelHudPresentation, LEVEL_HUD_FADE_SECS, LEVEL_HUD_HEIGHT,
    LEVEL_HUD_HIDE_DELAY_SECS, LEVEL_HUD_RIGHT_INSET, LEVEL_HUD_WIDTH,
};
pub use modifier::ModifierKey;
pub use opensuite::OpenSuiteConfig;
pub use panic_log::{
    format_caught_panic, format_panic, login_service_available, should_sync_login_item_on_launch,
};
pub use presets::{LayoutPreset, PresetCatalog};
pub use scroll::{ScrollEngine, ScrollTick};
pub use shape::{ShapeDefinition, ShapeLibrary, ShapeMatch, ShapeTrainer};
pub use slider::{SliderConfiguration, SliderEngine, SliderUpdate};
pub use trackpad::{MockTrackpadInputProvider, TrackpadFrame, TrackpadTouch};
pub use ui::{
    clutching_detail, diagram_region_label, edge_slider_label, edge_stepper_layout,
    landscape_trackpad_frame, next_slider_binding, pad_status_detail, pad_status_title,
    permission_pill, stepper_controls_overlap, PermissionPill, SettingsPane, StepperControlLayout,
    TrackpadDiagram, OPENSUITE_CONFIG_DISPLAY, TRACKPAD_DIAGRAM_ASPECT,
};
pub use unistroke::{RecognitionResult, UnistrokeRecognizer, UnistrokeTemplate};
pub use update::{ReleaseInfo, UpdateCatalog, UpdateError};
pub use window_lifecycle::{
    accessibility_notification_should_refresh_window, retained_handle_survives_close,
    should_refresh_visible_window, StoredWindowPhase, APPKIT_NSWINDOW_RELEASED_WHEN_CLOSED_DEFAULT,
    APPKIT_PANEL_RELEASED_WHEN_CLOSED_DEFAULT, RETAINED_WINDOW_RELEASED_WHEN_CLOSED,
};
pub use zone::{PadZone, ZoneEnablement, ZoneHitTester, ZoneMetrics};

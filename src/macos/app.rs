use crate::macos::actions;
use crate::macos::event_tap;
use crate::macos::hud;
use crate::macos::level_hud;
use crate::macos::multitouch::{self, EDGE_LISTEN, EDGE_SLIDE_ACTIVE, PAD_ACTIVE};
use crate::macos::permissions;
use crate::macos::store;
use crate::macos::system;
use crate::macos::updater;
use crate::macos::window;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
#[allow(unused_imports)]
use objc2::DefinedClass;
use objc2::{class, define_class, msg_send, sel, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate, NSMenu, NSMenuItem,
    NSStatusBar, NSStatusItem, NSVariableStatusItemLength, NSWorkspace,
};
use objc2_foundation::{ns_string, NSNotification, NSObject, NSObjectProtocol, NSString};
use openpad_core::{
    cursor_freeze::pad_is_engaged, level_hud_kind_for_action, level_hud_should_present,
    ActivityKind, ActivityLog, AppSettings, CloseWindowBehavior, ConfigArchive,
    CustomPresetLibrary, EdgeRegion, HUDMode, HUDState, LevelHudKind, LevelHudPresentation,
    ModifierKey, PadAction, PadEngine, PadLayout, PresetCatalog, ShapeLibrary, SliderBinding,
    TrackpadFrame, TriggerGate, TriggerMode, ZoneEnablement,
};
use std::cell::RefCell;
use std::sync::atomic::Ordering;
use std::sync::Mutex;

thread_local! {
    static STATE: RefCell<Option<AppState>> = const { RefCell::new(None) };
}

static PENDING_FRAME: Mutex<Option<TrackpadFrame>> = Mutex::new(None);
static PENDING_FLAGS: Mutex<Option<u64>> = Mutex::new(None);
static PENDING_ESCAPE: Mutex<bool> = Mutex::new(false);

pub struct Snapshot {
    pub paused: bool,
    pub trigger_name: String,
    pub permission: bool,
    pub tap: bool,
    pub trackpad: bool,
    pub layout_name: String,
    pub left_binding: String,
    pub right_binding: String,
    pub bottom_binding: String,
    pub top_button: String,
    pub draw: String,
    pub shapes: String,
    pub rules: String,
    pub trigger_mode: String,
    pub freeze: bool,
    pub hud: String,
    pub login: bool,
    pub close: String,
    pub memory_mb: f64,
    pub log: String,
    pub edge_enabled: bool,
    pub edge_width: f64,
    pub corner_size: f64,
    pub edge_sensitivity: f64,
    pub corner_top_left: String,
    pub corner_top_right: String,
    pub corner_bottom_left: String,
    pub corner_bottom_right: String,
    pub check_for_updates: bool,
    pub version: String,
    pub pad_active: bool,
    pub haptics: bool,
    pub left_enabled: bool,
    pub right_enabled: bool,
    pub bottom_enabled: bool,
    pub top_enabled: bool,
    pub draw_enabled: bool,
    pub update_status: String,
    pub preset_index: usize,
    pub preset_titles: Vec<String>,
    pub default_layout_name: String,
    pub edge_left: String,
    pub edge_right: String,
    pub edge_top: String,
    pub edge_bottom: String,
    pub edge_settings: openpad_core::EdgeGestureSettings,
}

struct AppState {
    settings: AppSettings,
    engine: PadEngine,
    gate: TriggerGate,
    log: ActivityLog,
    permission: bool,
    trackpad: bool,
    hud: HUDState,
    status_item: Option<Retained<NSStatusItem>>,
}

pub fn run() {
    let Some(mtm) = MainThreadMarker::new() else {
        eprintln!("OpenPad must start on the main thread");
        return;
    };
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    let delegate = AppDelegate::new(mtm);
    app.setDelegate(Some(objc2::runtime::ProtocolObject::from_ref(&*delegate)));
    // NSApplication holds the delegate weakly.
    std::mem::forget(delegate);
    app.run();
}

fn with_state<R>(f: impl FnOnce(&mut AppState) -> R) -> Option<R> {
    STATE.with(|cell| match cell.try_borrow_mut() {
        Ok(mut slot) => slot.as_mut().map(f),
        Err(_) => {
            eprintln!("OpenPad: skipped re-entrant state access");
            None
        }
    })
}

pub fn snapshot() -> Snapshot {
    with_state(|state| {
        let layout = state.settings.default_layout();
        let live = state.engine.current_layout();
        Snapshot {
            paused: state.settings.paused,
            trigger_name: state.settings.trigger_key.display_name().into(),
            permission: state.permission,
            tap: event_tap::is_tap_active(),
            trackpad: state.trackpad,
            layout_name: live.name.clone(),
            left_binding: layout.left_slider.binding.display_name().into(),
            right_binding: layout.right_slider.binding.display_name().into(),
            bottom_binding: layout.bottom_slider.binding.display_name().into(),
            top_button: layout
                .buttons
                .first()
                .map(|button| button.label.clone())
                .unwrap_or_else(|| "None".into()),
            draw: if layout.zones.middle_draw {
                "On".into()
            } else {
                "Off".into()
            },
            shapes: state
                .settings
                .global_shapes
                .iter()
                .map(|shape| shape.name.clone())
                .collect::<Vec<_>>()
                .join(", "),
            rules: state
                .settings
                .app_rules
                .iter()
                .map(|rule| format!("{} → {}", rule.app_name, rule.bundle_identifier))
                .collect::<Vec<_>>()
                .join("\n"),
            trigger_mode: state.settings.trigger_mode.display_name().into(),
            freeze: state.settings.freeze_cursor_while_active,
            hud: state.settings.hud_mode.display_name().into(),
            login: state.settings.launch_at_login,
            close: state.settings.close_window_behavior.display_name().into(),
            memory_mb: resident_mb(),
            log: state
                .log
                .entries
                .iter()
                .rev()
                .take(12)
                .map(|entry| format!("{}  {}", entry.kind.as_str(), entry.message))
                .collect::<Vec<_>>()
                .join("\n"),
            edge_enabled: state.settings.edge_gestures.enabled,
            edge_width: state.settings.edge_gestures.edge_width,
            corner_size: state.settings.edge_gestures.corner_size,
            edge_sensitivity: state.settings.edge_gestures.sensitivity,
            corner_top_left: state.settings.edge_gestures.top_left.display_name(),
            corner_top_right: state.settings.edge_gestures.top_right.display_name(),
            corner_bottom_left: state.settings.edge_gestures.bottom_left.display_name(),
            corner_bottom_right: state.settings.edge_gestures.bottom_right.display_name(),
            check_for_updates: state.settings.check_for_updates,
            version: updater::current_version(),
            pad_active: state.engine.trigger_held && !state.settings.paused,
            haptics: state.settings.haptics_enabled,
            left_enabled: layout.zones.left_edge,
            right_enabled: layout.zones.right_edge,
            bottom_enabled: layout.zones.bottom_edge,
            top_enabled: layout.zones.top_buttons,
            draw_enabled: layout.zones.middle_draw,
            update_status: updater::status(),
            preset_index: state.settings.selected_preset_index(),
            preset_titles: PresetCatalog::popup_titles(&state.settings),
            default_layout_name: layout.name.clone(),
            edge_left: state.settings.edge_gestures.left.display_name().into(),
            edge_right: state.settings.edge_gestures.right.display_name().into(),
            edge_top: state.settings.edge_gestures.top.display_name().into(),
            edge_bottom: state.settings.edge_gestures.bottom.display_name().into(),
            edge_settings: state.settings.edge_gestures.clone(),
        }
    })
    .unwrap_or(Snapshot {
        paused: false,
        trigger_name: "Right Option".into(),
        permission: false,
        tap: false,
        trackpad: false,
        layout_name: "Everyday".into(),
        left_binding: "Display Brightness".into(),
        right_binding: "Volume".into(),
        bottom_binding: "Off".into(),
        top_button: "Play/Pause".into(),
        draw: "On".into(),
        shapes: String::new(),
        rules: String::new(),
        trigger_mode: "Hold".into(),
        freeze: true,
        hud: "Full Pad Overlay".into(),
        login: false,
        close: "Keep in Dock".into(),
        memory_mb: 0.0,
        log: String::new(),
        edge_enabled: false,
        edge_width: 0.08,
        corner_size: 0.14,
        edge_sensitivity: 1.0,
        corner_top_left: "Mission Control".into(),
        corner_top_right: "Mute".into(),
        corner_bottom_left: "Lock Screen".into(),
        corner_bottom_right: "Spotlight".into(),
        check_for_updates: true,
        version: updater::current_version(),
        pad_active: false,
        haptics: true,
        left_enabled: true,
        right_enabled: true,
        bottom_enabled: false,
        top_enabled: true,
        draw_enabled: true,
        update_status: updater::status(),
        preset_index: PresetCatalog::STARTER.len(),
        preset_titles: PresetCatalog::popup_titles(&PresetCatalog::factory_settings()),
        default_layout_name: "Everyday".into(),
        edge_left: "Display Brightness".into(),
        edge_right: "Volume".into(),
        edge_top: "Keyboard Brightness".into(),
        edge_bottom: "Media Scrub".into(),
        edge_settings: openpad_core::EdgeGestureSettings::default(),
    })
}

fn start_runtime(mtm: MainThreadMarker) {
    let settings = store::load();
    store::save(&settings);
    let mut engine = PadEngine::new(settings.clone());
    engine.set_frontmost_bundle_identifier(
        NSWorkspace::sharedWorkspace()
            .frontmostApplication()
            .and_then(|app| app.bundleIdentifier())
            .map(|id| id.to_string()),
    );
    let mut gate = TriggerGate::new(settings.trigger_mode);
    gate.mode = settings.trigger_mode;
    STATE.with(|cell| {
        if let Ok(mut slot) = cell.try_borrow_mut() {
            *slot = Some(AppState {
                settings,
                engine,
                gate,
                log: ActivityLog::default(),
                permission: permissions::is_trusted(),
                trackpad: false,
                hud: HUDState::hidden(),
                status_item: None,
            });
        }
    });

    event_tap::set_callbacks(on_flags, on_escape);
    event_tap::start();
    multitouch::set_handler(Box::new(|frame| {
        if let Ok(mut slot) = PENDING_FRAME.lock() {
            *slot = Some(frame);
        }
        dispatch_main();
    }));
    let trackpad_ok = multitouch::start().is_ok();
    with_state(|state| {
        state.trackpad = trackpad_ok;
        state.log.append(ActivityKind::Info, "OpenPad ready");
        install_status_item(state, mtm);
        apply_runtime_with_login(state, false);
        updater::check_on_launch(state.settings.check_for_updates);
        schedule_update_timer(mtm);
    });
    if !permissions::is_trusted() {
        permissions::prompt_if_needed();
    }
    observe_workspace();
    // The settings window is created lazily from the menu bar.
}

fn install_status_item(state: &mut AppState, mtm: MainThreadMarker) {
    let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    if let Some(button) = item.button(mtm) {
        if let Some(image) =
            objc2_app_kit::NSImage::imageWithSystemSymbolName_accessibilityDescription(
                ns_string!("hand.draw"),
                Some(ns_string!("OpenPad")),
            )
        {
            image.setTemplate(true);
            button.setImage(Some(&image));
            button.setTitle(ns_string!(""));
        } else {
            button.setTitle(ns_string!("OpenPad"));
        }
        button.setToolTip(Some(ns_string!("OpenPad")));
    }
    let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), ns_string!("OpenPad"));
    if let Some(handler) = window::gui_handler(mtm) {
        add_menu_item(
            &menu,
            mtm,
            "Open OpenPad…",
            sel!(openWindow:),
            &handler,
            Some("macwindow"),
        );
        add_menu_item(
            &menu,
            mtm,
            "Pause / Resume",
            sel!(menuPause:),
            &handler,
            Some("pause.circle"),
        );
        add_menu_item(
            &menu,
            mtm,
            "Toggle Edge & Corner Gestures",
            sel!(menuToggleEdges:),
            &handler,
            Some("rectangle.split.3x1"),
        );
        add_menu_item(
            &menu,
            mtm,
            "Check for Updates…",
            sel!(menuCheckUpdates:),
            &handler,
            Some("arrow.triangle.2.circlepath"),
        );
        menu.addItem(&NSMenuItem::separatorItem(mtm));
        add_menu_item(
            &menu,
            mtm,
            "Quit OpenPad",
            sel!(quitApp:),
            &handler,
            Some("xmark.circle"),
        );
    }
    item.setMenu(Some(&menu));
    state.status_item = Some(item);
}

fn add_menu_item(
    menu: &NSMenu,
    mtm: MainThreadMarker,
    title: &str,
    action: objc2::runtime::Sel,
    handler: &AnyObject,
    symbol: Option<&str>,
) {
    let item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str(title),
            Some(action),
            ns_string!(""),
        )
    };
    unsafe { item.setTarget(Some(handler)) };
    if let Some(symbol) = symbol {
        if let Some(image) =
            objc2_app_kit::NSImage::imageWithSystemSymbolName_accessibilityDescription(
                &NSString::from_str(symbol),
                Some(&NSString::from_str(title)),
            )
        {
            item.setImage(Some(&image));
        }
    }
    menu.addItem(&item);
}

fn observe_workspace() {
    let Some(observer) = AppDelegate::shared_observer() else {
        eprintln!("OpenPad: could not create workspace observer");
        return;
    };
    unsafe {
        let center: Option<Retained<AnyObject>> = msg_send![class!(NSWorkspace), sharedWorkspace];
        if let Some(center) = center {
            let note_center: Option<Retained<AnyObject>> = msg_send![&center, notificationCenter];
            if let Some(note_center) = note_center {
                let _: () = msg_send![
                    &note_center,
                    addObserver: &*observer,
                    selector: sel!(appActivated:),
                    name: ns_string!("NSWorkspaceDidActivateApplicationNotification"),
                    object: std::ptr::null::<AnyObject>()
                ];
            }
        }
        let dist: Option<Retained<AnyObject>> =
            msg_send![class!(NSDistributedNotificationCenter), defaultCenter];
        if let Some(dist) = dist {
            let _: () = msg_send![
                &dist,
                addObserver: &*observer,
                selector: sel!(accessibilityChanged:),
                name: ns_string!("com.apple.accessibility.api"),
                object: std::ptr::null::<AnyObject>()
            ];
        }
    }
}

fn on_flags(flags: u64) {
    if let Ok(mut slot) = PENDING_FLAGS.lock() {
        *slot = Some(flags);
    }
    handle_pending();
}

fn on_escape() {
    if let Ok(mut slot) = PENDING_ESCAPE.lock() {
        *slot = true;
    }
    handle_pending();
}

fn dispatch_main() {
    unsafe {
        dispatch_async_f(
            std::ptr::addr_of!(_dispatch_main_q) as *mut std::ffi::c_void,
            std::ptr::null_mut(),
            Some(main_drain),
        );
    }
}

extern "C" fn main_drain(_: *mut std::ffi::c_void) {
    crate::macos::safety::guard("main_drain", handle_pending);
}

fn handle_pending() {
    if let Some(flags) = PENDING_FLAGS.lock().ok().and_then(|mut slot| slot.take()) {
        with_state(|state| handle_flags(state, flags));
    }
    let escape = PENDING_ESCAPE
        .lock()
        .ok()
        .map(|mut slot| std::mem::take(&mut *slot))
        .unwrap_or(false);
    if escape {
        with_state(deactivate_from_escape);
        level_hud::hide_now();
    }
    if let Some(frame) = PENDING_FRAME.lock().ok().and_then(|mut slot| slot.take()) {
        with_state(|state| {
            let output = state.engine.handle_frame(&frame);
            apply_output(state, output);
        });
    }
}

fn handle_flags(state: &mut AppState, flags: u64) {
    let held = state.settings.trigger_key.is_held(flags);
    let active = state.gate.update(held);
    if active != state.engine.trigger_held {
        let output = state.engine.set_trigger_held(active);
        state.log.append(
            ActivityKind::Trigger,
            if active {
                "Pad activated"
            } else {
                "Pad released"
            },
        );
        apply_output(state, output);
    }
}

fn deactivate_from_escape(state: &mut AppState) {
    if !state.engine.trigger_held && !state.gate.pad_active {
        let output = state.engine.cancel_edge_gesture();
        apply_output(state, output);
        return;
    }
    state.gate.force_deactivate();
    let output = state.engine.set_trigger_held(false);
    state
        .log
        .append(ActivityKind::Trigger, "Pad cancelled with Escape");
    apply_output(state, output);
}

fn present_level_hud(state: &AppState, actions: &[PadAction]) {
    if state.settings.paused {
        level_hud::hide_now();
        return;
    }
    let Some(kind) = level_hud_should_present(state.engine.active_level_hud(), actions) else {
        return;
    };
    level_hud::show(live_level_presentation(kind));
}

fn live_level_presentation(kind: LevelHudKind) -> LevelHudPresentation {
    match kind {
        LevelHudKind::Volume => {
            LevelHudPresentation::new(kind, f64::from(system::volume()), system::is_muted())
        }
        LevelHudKind::Brightness => {
            LevelHudPresentation::new(kind, f64::from(system::brightness()), false)
        }
    }
}

fn apply_output(state: &mut AppState, output: openpad_core::PadEngineOutput) {
    let pad_active = pad_is_engaged(state.engine.trigger_held, state.settings.paused);
    PAD_ACTIVE.store(pad_active, Ordering::Relaxed);
    let edge_slide = !pad_active
        && !state.settings.paused
        && state.settings.edge_gestures.enabled
        && output.suppress_pointer;
    EDGE_SLIDE_ACTIVE.store(edge_slide, Ordering::Relaxed);
    EDGE_LISTEN.store(
        state.settings.edge_gestures.enabled && !state.settings.paused,
        Ordering::Relaxed,
    );
    let freeze = (pad_active && state.settings.freeze_cursor_while_active) || edge_slide;
    if freeze && !event_tap::is_tap_active() {
        event_tap::ensure_tap_running();
    }
    event_tap::set_freeze_wanted(freeze);
    event_tap::set_engine_suppress(output.suppress_pointer || freeze);
    let fired = output
        .actions
        .iter()
        .any(|action| *action != PadAction::None);
    if fired || output.haptic_tick {
        haptic();
    }
    for action in &output.actions {
        actions::perform(action);
        if *action != PadAction::None {
            state
                .log
                .append(ActivityKind::Action, action.display_name());
        }
    }
    present_level_hud(state, &output.actions);
    state.hud = output.hud;
    if pad_active {
        hud::update(
            &state.hud,
            state.settings.hud_position,
            state.settings.hud_opacity,
            state.settings.hud_scale,
        );
    } else {
        hud::hide();
    }
}

fn apply_runtime(state: &mut AppState) {
    apply_runtime_with_login(state, true);
}

fn apply_runtime_with_login(state: &mut AppState, force_login_sync: bool) {
    state.engine.update_settings(state.settings.clone());
    state.gate.mode = state.settings.trigger_mode;
    if force_login_sync
        || openpad_core::should_sync_login_item_on_launch(state.settings.launch_at_login)
    {
        set_launch_at_login(state.settings.launch_at_login);
    }
    EDGE_LISTEN.store(
        state.settings.edge_gestures.enabled && !state.settings.paused,
        Ordering::Relaxed,
    );
    if state.settings.paused || !state.engine.trigger_held {
        PAD_ACTIVE.store(false, Ordering::Relaxed);
        if !EDGE_SLIDE_ACTIVE.load(Ordering::Relaxed) {
            event_tap::set_freeze_wanted(false);
            event_tap::set_engine_suppress(false);
            hud::hide();
        }
        if state.settings.paused {
            level_hud::hide_now();
        }
    }
    window::apply_close_policy(
        state.settings.close_window_behavior == CloseWindowBehavior::MenuBarOnly,
    );
    store::save(&state.settings);
    state.log.append(
        ActivityKind::Info,
        format!(
            "Live settings applied · {} · edges {}",
            state.engine.current_layout().name,
            if state.settings.edge_gestures.enabled {
                "on"
            } else {
                "off"
            }
        ),
    );
}

fn persist(mutate: impl FnOnce(&mut AppSettings)) {
    with_state(|state| {
        mutate(&mut state.settings);
        apply_runtime(state);
    });
    window::refresh_if_visible();
}

pub fn toggle_paused() {
    persist(|settings| settings.paused = !settings.paused);
}

pub fn request_permission() {
    permissions::prompt_if_needed();
    permissions::open_system_settings();
    recheck_permission();
}

pub fn recheck_permission() {
    with_state(|state| {
        state.permission = permissions::is_trusted();
        if state.permission {
            event_tap::ensure_tap_running();
        }
    });
    // Safe when no settings window exists or the retained window is closed.
    window::refresh_if_visible();
}

pub fn test_action(action: PadAction) {
    actions::perform(&action);
    if let Some(kind) = level_hud_kind_for_action(&action) {
        level_hud::show(live_level_presentation(kind));
    }
    with_state(|state| {
        state.log.append(
            ActivityKind::Action,
            format!("Tested {}", action.display_name()),
        )
    });
}

pub fn toggle_zone(mutate: impl FnOnce(&mut ZoneEnablement)) {
    persist(|settings| {
        let id = settings.default_layout_id;
        if let Some(layout) = settings.layouts.iter_mut().find(|layout| layout.id == id) {
            mutate(&mut layout.zones);
        }
    });
}

pub fn set_left_binding(binding: SliderBinding) {
    persist(|settings| {
        let id = settings.default_layout_id;
        if let Some(layout) = settings.layouts.iter_mut().find(|layout| layout.id == id) {
            layout.left_slider.binding = binding;
        }
    });
}

pub fn set_right_binding(binding: SliderBinding) {
    persist(|settings| {
        let id = settings.default_layout_id;
        if let Some(layout) = settings.layouts.iter_mut().find(|layout| layout.id == id) {
            layout.right_slider.binding = binding;
        }
    });
}

pub fn cycle_left_binding() {
    persist(|settings| {
        let id = settings.default_layout_id;
        if let Some(layout) = settings.layouts.iter_mut().find(|layout| layout.id == id) {
            layout.left_slider.binding =
                openpad_core::next_slider_binding(&layout.left_slider.binding);
        }
    });
}

pub fn cycle_right_binding() {
    persist(|settings| {
        let id = settings.default_layout_id;
        if let Some(layout) = settings.layouts.iter_mut().find(|layout| layout.id == id) {
            layout.right_slider.binding =
                openpad_core::next_slider_binding(&layout.right_slider.binding);
        }
    });
}

pub fn cycle_bottom_binding() {
    persist(|settings| {
        let id = settings.default_layout_id;
        if let Some(layout) = settings.layouts.iter_mut().find(|layout| layout.id == id) {
            layout.bottom_slider.binding =
                openpad_core::next_slider_binding(&layout.bottom_slider.binding);
        }
    });
}

pub fn set_trigger_index(index: usize) {
    if let Some(key) = ModifierKey::ALL.get(index).copied() {
        set_trigger(key);
    }
}

pub fn set_top_action(action: PadAction, label: &str) {
    persist(|settings| {
        let id = settings.default_layout_id;
        if let Some(layout) = settings.layouts.iter_mut().find(|layout| layout.id == id) {
            if let Some(button) = layout.buttons.first_mut() {
                button.action = action;
                button.label = label.into();
            } else {
                layout.buttons = PadLayout::default_buttons();
            }
        }
    });
}

pub fn add_button() {
    persist(|settings| {
        let id = settings.default_layout_id;
        if let Some(layout) = settings.layouts.iter_mut().find(|layout| layout.id == id) {
            if layout.buttons.len() < 8 {
                layout
                    .buttons
                    .push(openpad_core::PadButton::new("Button", PadAction::PlayPause));
            }
        }
    });
}

pub fn apply_preset_index(index: usize) {
    with_state(|state| {
        let catalog: Vec<_> = PresetCatalog::STARTER
            .iter()
            .chain(PresetCatalog::ALL.iter())
            .collect();
        if let Some(preset) = catalog.get(index) {
            state.settings.apply_catalog_preset(preset.id);
        } else {
            let custom_index = index.saturating_sub(catalog.len());
            if let Some(id) = state
                .settings
                .custom_presets
                .get(custom_index)
                .map(|preset| preset.id)
            {
                state.settings.apply_custom_preset(id);
            }
        }
        apply_runtime(state);
        let settings = state.settings.clone();
        state.engine.apply_user_preset(settings);
        state.log.append(
            ActivityKind::Info,
            format!("Preset {} is live", state.engine.current_layout().name),
        );
    });
    window::refresh_if_visible();
}

pub fn save_custom_preset() {
    persist(|settings| {
        let preset = CustomPresetLibrary::save_current("Custom", settings);
        settings.custom_presets.push(preset);
    });
}

pub fn restore_shapes() {
    persist(|settings| {
        settings.global_shapes = ShapeLibrary::built_in_shapes();
        if let Some(layout) = settings
            .layouts
            .iter_mut()
            .find(|layout| layout.id == settings.default_layout_id)
        {
            layout.shapes = ShapeLibrary::built_in_shapes();
        }
    });
}

pub fn set_trigger(key: ModifierKey) {
    persist(|settings| settings.trigger_key = key);
}
pub fn set_trigger_mode(mode: TriggerMode) {
    persist(|settings| settings.trigger_mode = mode);
}
pub fn toggle_freeze() {
    persist(|settings| settings.freeze_cursor_while_active = !settings.freeze_cursor_while_active);
}
pub fn toggle_haptics() {
    persist(|settings| settings.haptics_enabled = !settings.haptics_enabled);
}
pub fn set_hud(mode: HUDMode) {
    persist(|settings| settings.hud_mode = mode);
}
pub fn toggle_login() {
    persist(|settings| settings.launch_at_login = !settings.launch_at_login);
}
pub fn toggle_menu_bar() {
    persist(|settings| {
        settings.close_window_behavior = match settings.close_window_behavior {
            CloseWindowBehavior::KeepInDock => CloseWindowBehavior::MenuBarOnly,
            CloseWindowBehavior::MenuBarOnly => CloseWindowBehavior::KeepInDock,
        };
    });
}

pub fn toggle_edge_gestures() {
    persist(|settings| settings.edge_gestures.enabled = !settings.edge_gestures.enabled);
}

pub fn nudge_edge_width(delta: f64) {
    persist(|settings| {
        settings.edge_gestures.edge_width =
            (settings.edge_gestures.edge_width + delta).clamp(0.03, 0.20);
    });
}

pub fn nudge_edge_sensitivity(delta: f64) {
    persist(|settings| {
        settings.edge_gestures.sensitivity =
            (settings.edge_gestures.sensitivity + delta).clamp(0.25, 4.0);
    });
}

pub fn cycle_corner(region: EdgeRegion) {
    persist(|settings| settings.edge_gestures.cycle_corner(region));
}

pub fn cycle_edge_binding(region: EdgeRegion) {
    persist(|settings| settings.edge_gestures.cycle_edge(region));
}

pub fn toggle_update_checks() {
    persist(|settings| settings.check_for_updates = !settings.check_for_updates);
}

pub fn check_for_updates() {
    updater::check_manual();
}

pub fn check_for_updates_silent() {
    updater::check_on_launch(true);
}

pub fn export_config() {
    with_state(|state| {
        if let Ok(data) = ConfigArchive::export(&state.settings) {
            let path = store::directory().join("OpenPad-export.json");
            let _ = std::fs::write(&path, data);
            state
                .log
                .append(ActivityKind::Info, format!("Exported {}", path.display()));
        }
    });
    window::refresh_if_visible();
}

pub fn import_config() {
    let path = store::directory().join("OpenPad-export.json");
    if let Ok(data) = std::fs::read(&path) {
        if let Ok(settings) = ConfigArchive::import_settings(&data) {
            persist(|current| *current = settings);
        }
    }
}

pub fn reset_defaults() {
    persist(|settings| *settings = PresetCatalog::factory_settings());
}

pub fn clear_log() {
    with_state(|state| state.log.clear());
    window::refresh_if_visible();
}

fn haptic() {
    unsafe {
        let manager: Option<Retained<AnyObject>> =
            msg_send![class!(NSHapticFeedbackManager), defaultPerformer];
        let Some(manager) = manager else { return };
        let _: () = msg_send![&manager, performFeedbackPattern: 1isize, performanceTime: 0usize];
    }
}

fn set_launch_at_login(enabled: bool) {
    let mut err = [0i8; 512];
    let status = unsafe {
        OpenPadSetLaunchAtLogin(
            if enabled { 1 } else { 0 },
            err.as_mut_ptr(),
            err.len() as i32,
        )
    };
    if status != 0 {
        let message = unsafe { std::ffi::CStr::from_ptr(err.as_ptr()) }
            .to_string_lossy()
            .into_owned();
        crate::macos::safety::log_line(&format!("OpenPad launch-at-login: {message}"));
    }
}

extern "C" {
    fn OpenPadSetLaunchAtLogin(enabled: i32, err: *mut i8, err_len: i32) -> i32;
}

fn schedule_update_timer(mtm: MainThreadMarker) {
    crate::macos::safety::guard("scheduleUpdateTimer", || {
        let Some(handler) = window::gui_handler(mtm) else {
            return;
        };
        unsafe {
            let timer_class = class!(NSTimer);
            let _: Option<Retained<AnyObject>> = msg_send![
                timer_class,
                scheduledTimerWithTimeInterval: 21600.0f64,
                target: &*handler,
                selector: sel!(checkUpdatesTimer:),
                userInfo: std::ptr::null::<AnyObject>(),
                repeats: true
            ];
        }
    });
}

fn resident_mb() -> f64 {
    0.0
}

struct DelegateIvars;

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = DelegateIvars]
    struct AppDelegate;

    unsafe impl NSObjectProtocol for AppDelegate {}

    unsafe impl NSApplicationDelegate for AppDelegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_finish_launching(&self, _notification: &NSNotification) {
            let mtm = self.mtm();
            crate::macos::safety::guard("applicationDidFinishLaunching", || start_runtime(mtm));
        }

        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn should_handle_reopen(&self, _sender: &NSApplication, _flag: bool) -> bool {
            crate::macos::safety::guard("applicationShouldHandleReopen", window::show);
            true
        }

        #[unsafe(method(applicationShouldTerminateAfterLastWindowClosed:))]
        fn should_terminate_after_last_window(&self, _sender: &NSApplication) -> bool {
            false
        }

        #[unsafe(method(applicationDidBecomeActive:))]
        fn did_become_active(&self, _notification: &NSNotification) {
            crate::macos::safety::guard("applicationDidBecomeActive", recheck_permission);
        }

        #[unsafe(method(applicationWillTerminate:))]
        fn will_terminate(&self, _notification: &NSNotification) {
            crate::macos::safety::guard("applicationWillTerminate", || {
                PAD_ACTIVE.store(false, Ordering::Relaxed);
                EDGE_LISTEN.store(false, Ordering::Relaxed);
                EDGE_SLIDE_ACTIVE.store(false, Ordering::Relaxed);
                event_tap::stop();
                multitouch::stop();
                hud::hide();
                level_hud::hide_now();
                with_state(|state| store::save(&state.settings));
            });
        }
    }

    impl AppDelegate {
        #[unsafe(method(appActivated:))]
        fn app_activated(&self, notification: &NSNotification) {
            let notification = notification as *const NSNotification;
            crate::macos::safety::guard("appActivated", || unsafe {
                let notification = &*notification;
                let info: *mut AnyObject = msg_send![notification, userInfo];
                if info.is_null() {
                    return;
                }
                let app: *mut AnyObject = msg_send![info, objectForKey: ns_string!("NSWorkspaceApplicationKey")];
                if app.is_null() {
                    return;
                }
                let bundle: *mut NSString = msg_send![app, bundleIdentifier];
                let identifier = if bundle.is_null() {
                    None
                } else {
                    Some((*bundle).to_string())
                };
                with_state(|state| state.engine.set_frontmost_bundle_identifier(identifier));
            });
        }

        #[unsafe(method(accessibilityChanged:))]
        fn accessibility_changed(&self, _notification: &NSNotification) {
            crate::macos::safety::guard("accessibilityChanged", || {
                // Privacy & Security can post this more than once, including
                // when the settings window was never opened or was closed.
                recheck_permission();
            });
        }
    }
);

impl AppDelegate {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(DelegateIvars);
        unsafe { msg_send![super(this), init] }
    }

    fn shared_observer() -> Option<Retained<AppDelegate>> {
        let mtm = MainThreadMarker::new()?;
        OBSERVER.with(|cell| {
            let mut slot = cell.try_borrow_mut().ok()?;
            if slot.is_none() {
                *slot = Some(AppDelegate::new(mtm));
            }
            slot.as_ref().cloned()
        })
    }
}

thread_local! {
    static OBSERVER: RefCell<Option<Retained<AppDelegate>>> = const { RefCell::new(None) };
}

#[link(name = "System", kind = "dylib")]
extern "C" {
    static _dispatch_main_q: std::ffi::c_void;
    fn dispatch_async_f(
        queue: *mut std::ffi::c_void,
        context: *mut std::ffi::c_void,
        work: Option<extern "C" fn(*mut std::ffi::c_void)>,
    );
}

#[link(name = "ServiceManagement", kind = "framework")]
extern "C" {}

use crate::macos::app;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
#[allow(unused_imports)]
use objc2::DefinedClass;
use objc2::{class, define_class, msg_send, sel, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSButton, NSTextField,
    NSView, NSWindow, NSWindowStyleMask,
};
use objc2_foundation::{NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString};
use openpad_core::{
    ActionCatalog, EdgeRegion, HUDMode, ModifierKey, PadAction, PresetCatalog, SliderBinding,
    TriggerMode,
};
use std::cell::RefCell;

const SECTIONS: [&str; 8] = [
    "Overview",
    "Zones & Actions",
    "Edge & Corners",
    "Presets",
    "Shapes",
    "Layouts & Apps",
    "Trigger & Appearance",
    "Backup & Diagnostics",
];

thread_local! {
    static WINDOW: RefCell<Option<SettingsWindow>> = const { RefCell::new(None) };
}

struct SettingsWindow {
    window: Retained<NSWindow>,
    content: Retained<NSView>,
    section: usize,
}

pub fn is_visible() -> bool {
    WINDOW.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|ui| ui.window.isVisible())
            .unwrap_or(false)
    })
}

pub fn show() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    app.activate();
    WINDOW.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.is_none() {
            *slot = Some(SettingsWindow::create(mtm));
        }
        if let Some(ui) = slot.as_mut() {
            ui.rebuild();
            ui.window.makeKeyAndOrderFront(None);
        }
    });
}

pub fn refresh_if_visible() {
    WINDOW.with(|cell| {
        if let Some(ui) = cell.borrow_mut().as_mut() {
            if ui.window.isVisible() {
                ui.rebuild();
            }
        }
    });
}

pub fn apply_close_policy(menu_bar_only: bool) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    if is_visible() {
        return;
    }
    let app = NSApplication::sharedApplication(mtm);
    if menu_bar_only {
        app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    } else {
        app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    }
}

impl SettingsWindow {
    fn create(mtm: MainThreadMarker) -> Self {
        let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(960.0, 640.0));
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                rect,
                NSWindowStyleMask::Titled
                    | NSWindowStyleMask::Closable
                    | NSWindowStyleMask::Miniaturizable
                    | NSWindowStyleMask::Resizable,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        window.setTitle(&NSString::from_str("OpenPad"));
        window.center();
        let content = NSView::initWithFrame(NSView::alloc(mtm), rect);
        window.setContentView(Some(&content));
        Self {
            window,
            content,
            section: 0,
        }
    }

    fn rebuild(&mut self) {
        let mtm = self.content.mtm();
        let bounds = self.content.bounds();
        self.content.setSubviews(&objc2_foundation::NSArray::new());

        for (index, title) in SECTIONS.iter().enumerate() {
            let button = NSButton::initWithFrame(
                NSButton::alloc(mtm),
                NSRect::new(
                    NSPoint::new(12.0, bounds.size.height - 48.0 - index as f64 * 36.0),
                    NSSize::new(188.0, 28.0),
                ),
            );
            button.setTitle(&NSString::from_str(title));
            button.setTag(index as isize);
            unsafe {
                if let Some(target) = handler(mtm) {
                    button.setTarget(Some(target));
                }
                button.setAction(Some(sel!(selectSection:)));
            }
            self.content.addSubview(&button);
        }

        let mut y = bounds.size.height - 40.0;
        let x = 220.0;
        match self.section {
            0 => self.build_overview(mtm, x, &mut y),
            1 => self.build_zones(mtm, x, &mut y),
            2 => self.build_edges(mtm, x, &mut y),
            3 => self.build_presets(mtm, x, &mut y),
            4 => self.build_shapes(mtm, x, &mut y),
            5 => self.build_layouts(mtm, x, &mut y),
            6 => self.build_appearance(mtm, x, &mut y),
            _ => self.build_backup(mtm, x, &mut y),
        }
    }

    fn build_overview(&self, mtm: MainThreadMarker, x: f64, y: &mut f64) {
        let snap = app::snapshot();
        self.label(mtm, x, y, "OpenPad", 22.0);
        self.label(
            mtm,
            x,
            y,
            &if snap.paused {
                "Paused — trackpad behaves normally.".into()
            } else {
                format!(
                    "Enabled — hold {} to use the pad. The pointer stays put while the pad is active.",
                    snap.trigger_name
                )
            },
            13.0,
        );
        self.label(
            mtm,
            x,
            y,
            &format!(
                "Permission: {}    Event tap: {}    Trackpad: {}    Layout: {}",
                if snap.permission {
                    "Granted"
                } else {
                    "Not granted"
                },
                if snap.tap { "Live" } else { "Inactive" },
                if snap.trackpad {
                    "Connected"
                } else {
                    "Missing"
                },
                snap.layout_name
            ),
            12.0,
        );
        self.button(mtm, x, y, "Pause / Resume", sel!(togglePaused:));
        if !snap.permission {
            self.label(mtm, x, y, crate::macos::permissions::guidance(), 12.0);
        }
        self.button(mtm, x, y, "Request Permission", sel!(requestPermission:));
        self.button(mtm, x, y, "Recheck Permission", sel!(recheckPermission:));
        self.button(mtm, x, y, "Test Play/Pause", sel!(testPlayPause:));
        self.label(
            mtm,
            x,
            y,
            "Default top bar: one centered Play/Pause button.",
            12.0,
        );
        self.label(
            mtm,
            x,
            y,
            &format!(
                "Edge & corner gestures: {}    Updates: {}",
                if snap.edge_enabled { "On" } else { "Off" },
                if snap.check_for_updates { "On" } else { "Off" }
            ),
            12.0,
        );
    }

    fn build_edges(&self, mtm: MainThreadMarker, x: f64, y: &mut f64) {
        let snap = app::snapshot();
        self.label(mtm, x, y, "Edge & Corners", 20.0);
        self.label(
            mtm,
            x,
            y,
            "Optional always-on gestures. They stay quiet while the hold-to-pad mode is active.",
            12.0,
        );
        self.label(
            mtm,
            x,
            y,
            &format!(
                "Enabled: {}    Edge width: {:.2}    Sensitivity: {:.2}",
                if snap.edge_enabled { "On" } else { "Off" },
                snap.edge_width,
                snap.edge_sensitivity
            ),
            12.0,
        );
        self.label(
            mtm,
            x,
            y,
            "Right edge: Volume    Left: Brightness    Top: Keyboard light    Bottom: Media scrub",
            12.0,
        );
        self.label(
            mtm,
            x,
            y,
            &format!(
                "Corners — TL: {}   TR: {}   BL: {}   BR: {}",
                snap.corner_top_left,
                snap.corner_top_right,
                snap.corner_bottom_left,
                snap.corner_bottom_right
            ),
            12.0,
        );
        self.button(
            mtm,
            x,
            y,
            "Toggle Edge & Corner Gestures",
            sel!(toggleEdges:),
        );
        self.button(mtm, x, y, "Narrow Edge Zone", sel!(edgeWidthDown:));
        self.button(mtm, x, y, "Widen Edge Zone", sel!(edgeWidthUp:));
        self.button(mtm, x, y, "Lower Sensitivity", sel!(edgeSensDown:));
        self.button(mtm, x, y, "Raise Sensitivity", sel!(edgeSensUp:));
        self.button(mtm, x, y, "Cycle Top-Left Corner", sel!(cycleTopLeft:));
        self.button(mtm, x, y, "Cycle Top-Right Corner", sel!(cycleTopRight:));
        self.button(
            mtm,
            x,
            y,
            "Cycle Bottom-Left Corner",
            sel!(cycleBottomLeft:),
        );
        self.button(
            mtm,
            x,
            y,
            "Cycle Bottom-Right Corner",
            sel!(cycleBottomRight:),
        );
        self.button(mtm, x, y, "Toggle Update Checks", sel!(toggleUpdates:));
        self.button(mtm, x, y, "Check for Updates…", sel!(checkUpdates:));
    }

    fn build_zones(&self, mtm: MainThreadMarker, x: f64, y: &mut f64) {
        let snap = app::snapshot();
        self.label(mtm, x, y, "Zones & Actions", 20.0);
        self.label(
            mtm,
            x,
            y,
            &format!(
                "Left: {}   Right: {}   Bottom: {}   Top: {}   Draw: {}",
                snap.left_binding,
                snap.right_binding,
                snap.bottom_binding,
                snap.top_button,
                snap.draw
            ),
            12.0,
        );
        self.button(mtm, x, y, "Toggle Left Edge", sel!(toggleLeft:));
        self.button(mtm, x, y, "Toggle Right Edge", sel!(toggleRight:));
        self.button(mtm, x, y, "Toggle Bottom Edge", sel!(toggleBottom:));
        self.button(mtm, x, y, "Toggle Top Buttons", sel!(toggleTop:));
        self.button(mtm, x, y, "Toggle Draw Pad", sel!(toggleDraw:));
        self.button(mtm, x, y, "Left Slider: Volume", sel!(leftVolume:));
        self.button(mtm, x, y, "Left Slider: Brightness", sel!(leftBrightness:));
        self.button(mtm, x, y, "Right Slider: Volume", sel!(rightVolume:));
        self.button(
            mtm,
            x,
            y,
            "Right Slider: Brightness",
            sel!(rightBrightness:),
        );
        self.button(mtm, x, y, "Top Button: Play/Pause", sel!(buttonPlay:));
        self.button(
            mtm,
            x,
            y,
            "Top Button: Mission Control",
            sel!(buttonMission:),
        );
        self.button(mtm, x, y, "Add Top Button", sel!(addButton:));
        self.label(
            mtm,
            x,
            y,
            "Actions include shortcuts, apps, URLs, media, and shell commands.",
            12.0,
        );
        let titles: Vec<_> = ActionCatalog::items()
            .into_iter()
            .take(8)
            .map(|item| item.title)
            .collect();
        self.label(mtm, x, y, &format!("Catalog: {}", titles.join(", ")), 11.0);
    }

    fn build_presets(&self, mtm: MainThreadMarker, x: f64, y: &mut f64) {
        self.label(mtm, x, y, "Presets", 20.0);
        for (index, preset) in PresetCatalog::STARTER
            .iter()
            .chain(PresetCatalog::ALL.iter())
            .enumerate()
        {
            let button = NSButton::initWithFrame(
                NSButton::alloc(mtm),
                NSRect::new(NSPoint::new(x, *y - 28.0), NSSize::new(280.0, 26.0)),
            );
            button.setTitle(&NSString::from_str(preset.name));
            button.setTag(index as isize);
            unsafe {
                if let Some(target) = handler(mtm) {
                    button.setTarget(Some(target));
                }
                button.setAction(Some(sel!(applyPreset:)));
            }
            self.content.addSubview(&button);
            *y -= 30.0;
        }
        self.button(
            mtm,
            x,
            y,
            "Save Current as Custom Preset",
            sel!(saveCustom:),
        );
    }

    fn build_shapes(&self, mtm: MainThreadMarker, x: f64, y: &mut f64) {
        let snap = app::snapshot();
        self.label(mtm, x, y, "Shapes", 20.0);
        self.label(mtm, x, y, &snap.shapes, 12.0);
        self.label(
            mtm,
            x,
            y,
            "Circle → Mission Control, Checkmark → Notes, Z → Undo, Swipe Up → New Tab.",
            12.0,
        );
        self.button(mtm, x, y, "Restore Built-in Shapes", sel!(restoreShapes:));
    }

    fn build_layouts(&self, mtm: MainThreadMarker, x: f64, y: &mut f64) {
        let snap = app::snapshot();
        self.label(mtm, x, y, "Layouts & Apps", 20.0);
        self.label(mtm, x, y, &snap.rules, 12.0);
        self.label(
            mtm,
            x,
            y,
            "OpenPad switches layouts when the frontmost app changes.",
            12.0,
        );
    }

    fn build_appearance(&self, mtm: MainThreadMarker, x: f64, y: &mut f64) {
        let snap = app::snapshot();
        self.label(mtm, x, y, "Trigger & Appearance", 20.0);
        self.label(
            mtm,
            x,
            y,
            &format!(
                "Trigger: {}    Mode: {}    Freeze cursor: {}    HUD: {}    Login: {}    Close: {}",
                snap.trigger_name, snap.trigger_mode, snap.freeze, snap.hud, snap.login, snap.close
            ),
            12.0,
        );
        self.button(
            mtm,
            x,
            y,
            "Trigger: Right Option",
            sel!(triggerRightOption:),
        );
        self.button(mtm, x, y, "Trigger: Fn / Globe", sel!(triggerFn:));
        self.button(mtm, x, y, "Mode: Hold", sel!(modeHold:));
        self.button(mtm, x, y, "Mode: Toggle", sel!(modeToggle:));
        self.button(mtm, x, y, "Toggle Freeze Cursor", sel!(toggleFreeze:));
        self.button(mtm, x, y, "Toggle Haptics", sel!(toggleHaptics:));
        self.button(mtm, x, y, "HUD: Full Pad", sel!(hudFull:));
        self.button(mtm, x, y, "HUD: Minimal", sel!(hudMinimal:));
        self.button(mtm, x, y, "HUD: Off", sel!(hudOff:));
        self.button(mtm, x, y, "Toggle Launch at Login", sel!(toggleLogin:));
        self.button(mtm, x, y, "Toggle Menu Bar Only", sel!(toggleMenuBar:));
    }

    fn build_backup(&self, mtm: MainThreadMarker, x: f64, y: &mut f64) {
        let snap = app::snapshot();
        self.label(mtm, x, y, "Backup & Diagnostics", 20.0);
        self.label(
            mtm,
            x,
            y,
            &format!(
                "Version {}    Memory: {:.1} MB    Permission: {}    Event tap: {}",
                snap.version,
                snap.memory_mb,
                if snap.permission {
                    "Granted"
                } else {
                    "Not granted"
                },
                if snap.tap { "Live" } else { "Inactive" }
            ),
            12.0,
        );
        self.button(mtm, x, y, "Check for Updates…", sel!(checkUpdates:));
        self.button(mtm, x, y, "Export Config", sel!(exportConfig:));
        self.button(mtm, x, y, "Import Config", sel!(importConfig:));
        self.button(mtm, x, y, "Reset to Defaults", sel!(resetDefaults:));
        self.button(mtm, x, y, "Clear Activity Log", sel!(clearLog:));
        self.label(mtm, x, y, &snap.log, 11.0);
    }

    fn label(&self, mtm: MainThreadMarker, x: f64, y: &mut f64, text: &str, size: f64) {
        let field = NSTextField::initWithFrame(
            NSTextField::alloc(mtm),
            NSRect::new(NSPoint::new(x, *y - 22.0), NSSize::new(700.0, 22.0)),
        );
        field.setStringValue(&NSString::from_str(text));
        field.setEditable(false);
        field.setBordered(false);
        field.setDrawsBackground(false);
        unsafe {
            let font: Option<Retained<AnyObject>> =
                msg_send![class!(NSFont), systemFontOfSize: size];
            if let Some(font) = font {
                let _: () = msg_send![&field, setFont: &*font];
            }
        }
        self.content.addSubview(&field);
        *y -= 26.0;
    }

    fn button(
        &self,
        mtm: MainThreadMarker,
        x: f64,
        y: &mut f64,
        title: &str,
        action: objc2::runtime::Sel,
    ) {
        let button = NSButton::initWithFrame(
            NSButton::alloc(mtm),
            NSRect::new(NSPoint::new(x, *y - 28.0), NSSize::new(260.0, 26.0)),
        );
        button.setTitle(&NSString::from_str(title));
        unsafe {
            if let Some(target) = handler(mtm) {
                button.setTarget(Some(target));
            }
            button.setAction(Some(action));
        }
        self.content.addSubview(&button);
        *y -= 32.0;
    }
}

pub struct HandlerIvars;

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = HandlerIvars]
    pub struct GuiHandler;

    unsafe impl NSObjectProtocol for GuiHandler {}

    impl GuiHandler {
        #[unsafe(method(selectSection:))]
        fn select_section(&self, sender: &NSButton) {
            let tag = sender.tag() as usize;
            crate::macos::safety::guard("selectSection", || {
                WINDOW.with(|cell| {
                    if let Ok(mut slot) = cell.try_borrow_mut() {
                        if let Some(ui) = slot.as_mut() {
                            ui.section = tag;
                            ui.rebuild();
                        }
                    }
                });
            });
        }

        #[unsafe(method(togglePaused:))]
        fn toggle_paused(&self, _sender: &NSButton) { crate::macos::safety::guard("togglePaused", app::toggle_paused); }

        #[unsafe(method(requestPermission:))]
        fn request_permission(&self, _sender: &NSButton) { crate::macos::safety::guard("requestPermission", app::request_permission); }

        #[unsafe(method(recheckPermission:))]
        fn recheck_permission(&self, _sender: &NSButton) { crate::macos::safety::guard("recheckPermission", app::recheck_permission); }

        #[unsafe(method(testPlayPause:))]
        fn test_play(&self, _sender: &NSButton) { crate::macos::safety::guard("testPlayPause", || app::test_action(PadAction::PlayPause)); }

        #[unsafe(method(toggleLeft:))]
        fn toggle_left(&self, _sender: &NSButton) { crate::macos::safety::guard("toggleLeft", || app::toggle_zone(|z| z.left_edge = !z.left_edge)); }
        #[unsafe(method(toggleRight:))]
        fn toggle_right(&self, _sender: &NSButton) { crate::macos::safety::guard("toggleRight", || app::toggle_zone(|z| z.right_edge = !z.right_edge)); }
        #[unsafe(method(toggleBottom:))]
        fn toggle_bottom(&self, _sender: &NSButton) { crate::macos::safety::guard("toggleBottom", || app::toggle_zone(|z| z.bottom_edge = !z.bottom_edge)); }
        #[unsafe(method(toggleTop:))]
        fn toggle_top(&self, _sender: &NSButton) { crate::macos::safety::guard("toggleTop", || app::toggle_zone(|z| z.top_buttons = !z.top_buttons)); }
        #[unsafe(method(toggleDraw:))]
        fn toggle_draw(&self, _sender: &NSButton) { crate::macos::safety::guard("toggleDraw", || app::toggle_zone(|z| z.middle_draw = !z.middle_draw)); }

        #[unsafe(method(leftVolume:))]
        fn left_volume(&self, _sender: &NSButton) { crate::macos::safety::guard("leftVolume", || app::set_left_binding(SliderBinding::Volume)); }
        #[unsafe(method(leftBrightness:))]
        fn left_brightness(&self, _sender: &NSButton) { crate::macos::safety::guard("leftBrightness", || app::set_left_binding(SliderBinding::DisplayBrightness)); }
        #[unsafe(method(rightVolume:))]
        fn right_volume(&self, _sender: &NSButton) { crate::macos::safety::guard("rightVolume", || app::set_right_binding(SliderBinding::Volume)); }
        #[unsafe(method(rightBrightness:))]
        fn right_brightness(&self, _sender: &NSButton) { crate::macos::safety::guard("rightBrightness", || app::set_right_binding(SliderBinding::DisplayBrightness)); }
        #[unsafe(method(buttonPlay:))]
        fn button_play(&self, _sender: &NSButton) { crate::macos::safety::guard("buttonPlay", || app::set_top_action(PadAction::PlayPause, "Play/Pause")); }
        #[unsafe(method(buttonMission:))]
        fn button_mission(&self, _sender: &NSButton) { crate::macos::safety::guard("buttonMission", || app::set_top_action(PadAction::MissionControl, "Mission")); }
        #[unsafe(method(addButton:))]
        fn add_button(&self, _sender: &NSButton) { crate::macos::safety::guard("addButton", app::add_button); }

        #[unsafe(method(toggleEdges:))]
        fn toggle_edges(&self, _sender: &NSButton) { crate::macos::safety::guard("toggleEdges", app::toggle_edge_gestures); }
        #[unsafe(method(edgeWidthDown:))]
        fn edge_width_down(&self, _sender: &NSButton) { crate::macos::safety::guard("edgeWidthDown", || app::nudge_edge_width(-0.01)); }
        #[unsafe(method(edgeWidthUp:))]
        fn edge_width_up(&self, _sender: &NSButton) { crate::macos::safety::guard("edgeWidthUp", || app::nudge_edge_width(0.01)); }
        #[unsafe(method(edgeSensDown:))]
        fn edge_sens_down(&self, _sender: &NSButton) { crate::macos::safety::guard("edgeSensDown", || app::nudge_edge_sensitivity(-0.25)); }
        #[unsafe(method(edgeSensUp:))]
        fn edge_sens_up(&self, _sender: &NSButton) { crate::macos::safety::guard("edgeSensUp", || app::nudge_edge_sensitivity(0.25)); }
        #[unsafe(method(cycleTopLeft:))]
        fn cycle_top_left(&self, _sender: &NSButton) { crate::macos::safety::guard("cycleTopLeft", || app::cycle_corner(EdgeRegion::TopLeft)); }
        #[unsafe(method(cycleTopRight:))]
        fn cycle_top_right(&self, _sender: &NSButton) { crate::macos::safety::guard("cycleTopRight", || app::cycle_corner(EdgeRegion::TopRight)); }
        #[unsafe(method(cycleBottomLeft:))]
        fn cycle_bottom_left(&self, _sender: &NSButton) { crate::macos::safety::guard("cycleBottomLeft", || app::cycle_corner(EdgeRegion::BottomLeft)); }
        #[unsafe(method(cycleBottomRight:))]
        fn cycle_bottom_right(&self, _sender: &NSButton) { crate::macos::safety::guard("cycleBottomRight", || app::cycle_corner(EdgeRegion::BottomRight)); }
        #[unsafe(method(toggleUpdates:))]
        fn toggle_updates(&self, _sender: &NSButton) { crate::macos::safety::guard("toggleUpdates", app::toggle_update_checks); }
        #[unsafe(method(checkUpdates:))]
        fn check_updates(&self, _sender: &NSButton) { crate::macos::safety::guard("checkUpdates", app::check_for_updates); }

        #[unsafe(method(applyPreset:))]
        fn apply_preset(&self, sender: &NSButton) { let index = sender.tag() as usize; crate::macos::safety::guard("applyPreset", || app::apply_preset_index(index)); }
        #[unsafe(method(saveCustom:))]
        fn save_custom(&self, _sender: &NSButton) { crate::macos::safety::guard("saveCustom", app::save_custom_preset); }
        #[unsafe(method(restoreShapes:))]
        fn restore_shapes(&self, _sender: &NSButton) { crate::macos::safety::guard("restoreShapes", app::restore_shapes); }

        #[unsafe(method(triggerRightOption:))]
        fn trigger_right_option(&self, _sender: &NSButton) { crate::macos::safety::guard("triggerRightOption", || app::set_trigger(ModifierKey::RightOption)); }
        #[unsafe(method(triggerFn:))]
        fn trigger_fn(&self, _sender: &NSButton) { crate::macos::safety::guard("triggerFn", || app::set_trigger(ModifierKey::Fn)); }
        #[unsafe(method(modeHold:))]
        fn mode_hold(&self, _sender: &NSButton) { crate::macos::safety::guard("modeHold", || app::set_trigger_mode(TriggerMode::Hold)); }
        #[unsafe(method(modeToggle:))]
        fn mode_toggle(&self, _sender: &NSButton) { crate::macos::safety::guard("modeToggle", || app::set_trigger_mode(TriggerMode::Toggle)); }
        #[unsafe(method(toggleFreeze:))]
        fn toggle_freeze(&self, _sender: &NSButton) { crate::macos::safety::guard("toggleFreeze", app::toggle_freeze); }
        #[unsafe(method(toggleHaptics:))]
        fn toggle_haptics(&self, _sender: &NSButton) { crate::macos::safety::guard("toggleHaptics", app::toggle_haptics); }
        #[unsafe(method(hudFull:))]
        fn hud_full(&self, _sender: &NSButton) { crate::macos::safety::guard("hudFull", || app::set_hud(HUDMode::FullPad)); }
        #[unsafe(method(hudMinimal:))]
        fn hud_minimal(&self, _sender: &NSButton) { crate::macos::safety::guard("hudMinimal", || app::set_hud(HUDMode::Minimal)); }
        #[unsafe(method(hudOff:))]
        fn hud_off(&self, _sender: &NSButton) { crate::macos::safety::guard("hudOff", || app::set_hud(HUDMode::Off)); }
        #[unsafe(method(toggleLogin:))]
        fn toggle_login(&self, _sender: &NSButton) { crate::macos::safety::guard("toggleLogin", app::toggle_login); }
        #[unsafe(method(toggleMenuBar:))]
        fn toggle_menu_bar(&self, _sender: &NSButton) { crate::macos::safety::guard("toggleMenuBar", app::toggle_menu_bar); }

        #[unsafe(method(exportConfig:))]
        fn export_config(&self, _sender: &NSButton) { crate::macos::safety::guard("exportConfig", app::export_config); }
        #[unsafe(method(importConfig:))]
        fn import_config(&self, _sender: &NSButton) { crate::macos::safety::guard("importConfig", app::import_config); }
        #[unsafe(method(resetDefaults:))]
        fn reset_defaults(&self, _sender: &NSButton) { crate::macos::safety::guard("resetDefaults", app::reset_defaults); }
        #[unsafe(method(clearLog:))]
        fn clear_log(&self, _sender: &NSButton) { crate::macos::safety::guard("clearLog", app::clear_log); }

        #[unsafe(method(openWindow:))]
        fn open_window(&self, _sender: &AnyObject) {
            crate::macos::safety::guard("openWindow", show);
        }
        #[unsafe(method(quitApp:))]
        fn quit_app(&self, _sender: &AnyObject) {
            crate::macos::safety::guard("quitApp", || {
                if let Some(mtm) = MainThreadMarker::new() {
                    NSApplication::sharedApplication(mtm).terminate(None);
                }
            });
        }
        #[unsafe(method(menuPause:))]
        fn menu_pause(&self, _sender: &AnyObject) {
            crate::macos::safety::guard("menuPause", app::toggle_paused);
        }
        #[unsafe(method(menuToggleEdges:))]
        fn menu_toggle_edges(&self, _sender: &AnyObject) {
            crate::macos::safety::guard("menuToggleEdges", app::toggle_edge_gestures);
        }
        #[unsafe(method(menuCheckUpdates:))]
        fn menu_check_updates(&self, _sender: &AnyObject) {
            crate::macos::safety::guard("menuCheckUpdates", app::check_for_updates);
        }
        #[unsafe(method(checkUpdatesTimer:))]
        fn check_updates_timer(&self, _timer: &AnyObject) {
            crate::macos::safety::guard("checkUpdatesTimer", || {
                let snap = app::snapshot();
                if snap.check_for_updates {
                    app::check_for_updates_silent();
                }
            });
        }
    }
);

impl GuiHandler {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(HandlerIvars);
        unsafe { msg_send![super(this), init] }
    }
}

thread_local! {
    static HANDLER: RefCell<Option<Retained<GuiHandler>>> = const { RefCell::new(None) };
}

fn handler(mtm: MainThreadMarker) -> Option<&'static GuiHandler> {
    HANDLER.with(|cell| {
        let mut slot = cell.try_borrow_mut().ok()?;
        if slot.is_none() {
            *slot = Some(GuiHandler::new(mtm));
        }
        // Safety: retained for the process lifetime on the main thread.
        slot.as_ref()
            .map(|handler| unsafe { &*Retained::as_ptr(handler) })
    })
}

pub fn gui_handler(mtm: MainThreadMarker) -> Option<Retained<GuiHandler>> {
    HANDLER.with(|cell| {
        let mut slot = cell.try_borrow_mut().ok()?;
        if slot.is_none() {
            *slot = Some(GuiHandler::new(mtm));
        }
        slot.as_ref().cloned()
    })
}

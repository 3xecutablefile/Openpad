use crate::macos::app;
use crate::macos::trackpad_view::TrackpadDiagramView;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
#[allow(unused_imports)]
use objc2::DefinedClass;
use objc2::{define_class, msg_send, sel, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSButton, NSColor, NSFont,
    NSImage, NSPopUpButton, NSSegmentedControl, NSSwitch, NSTextField, NSTitlebarSeparatorStyle,
    NSView, NSVisualEffectBlendingMode, NSVisualEffectMaterial, NSVisualEffectState,
    NSVisualEffectView, NSWindow, NSWindowDelegate, NSWindowStyleMask, NSWindowTitleVisibility,
};
use objc2_foundation::{
    NSNotification, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString,
};
use openpad_core::{
    clutching_detail, edge_slider_label, pad_status_detail, pad_status_title, permission_pill,
    should_refresh_visible_window, EdgeRegion, HUDMode, ModifierKey, PadAction, SettingsPane,
    TriggerMode, OPENSUITE_CONFIG_DISPLAY, RETAINED_WINDOW_RELEASED_WHEN_CLOSED,
};
use std::cell::RefCell;

const WINDOW_WIDTH: f64 = 920.0;
const WINDOW_HEIGHT: f64 = 680.0;
const TITLEBAR: f64 = 52.0;
const PAD: f64 = 20.0;

thread_local! {
    static WINDOW: RefCell<Option<SettingsWindow>> = const { RefCell::new(None) };
}

struct SettingsWindow {
    window: Retained<NSWindow>,
    shell: Retained<NSVisualEffectView>,
    pane: SettingsPane,
    selected_region: EdgeRegion,
}

fn window_is_visible(window: &NSWindow) -> bool {
    window.isVisible()
}

pub fn is_visible() -> bool {
    WINDOW.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|ui| window_is_visible(&ui.window))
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
        let mut slot = cell.borrow_mut();
        let Some(ui) = slot.as_mut() else {
            return;
        };
        if should_refresh_visible_window(true, window_is_visible(&ui.window)) {
            ui.rebuild();
        }
    });
}

pub fn select_region(region: EdgeRegion) {
    WINDOW.with(|cell| {
        if let Ok(mut slot) = cell.try_borrow_mut() {
            if let Some(ui) = slot.as_mut() {
                ui.selected_region = region;
            }
        }
    });
    // Rebuild after mouseDown returns so the diagram view is not torn down mid-event.
    if let Some(mtm) = MainThreadMarker::new() {
        if let Some(handler) = gui_handler(mtm) {
            unsafe {
                let _: () = msg_send![
                    &*handler,
                    performSelector: sel!(refreshWindow:),
                    withObject: std::ptr::null::<AnyObject>(),
                    afterDelay: 0.0f64
                ];
            }
        }
    }
}

pub fn apply_close_policy(menu_bar_only: bool) {
    if is_visible() {
        return;
    }
    set_activation_for_closed_window(menu_bar_only);
}

fn on_settings_window_closed() {
    let snap = app::snapshot();
    set_activation_for_closed_window(snap.close == "Menu Bar Only");
}

fn set_activation_for_closed_window(menu_bar_only: bool) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let app = NSApplication::sharedApplication(mtm);
    if menu_bar_only {
        app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    } else {
        app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    }
}

impl SettingsWindow {
    fn create(mtm: MainThreadMarker) -> Self {
        let rect = NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(WINDOW_WIDTH, WINDOW_HEIGHT),
        );
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                rect,
                NSWindowStyleMask::Titled
                    | NSWindowStyleMask::Closable
                    | NSWindowStyleMask::Miniaturizable
                    | NSWindowStyleMask::Resizable
                    | NSWindowStyleMask::FullSizeContentView,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        window.setTitle(&NSString::from_str("OpenPad"));
        window.setTitleVisibility(NSWindowTitleVisibility::Hidden);
        window.setTitlebarAppearsTransparent(true);
        window.setTitlebarSeparatorStyle(NSTitlebarSeparatorStyle::None);
        window.setOpaque(false);
        window.setBackgroundColor(Some(&NSColor::clearColor()));
        window.setMinSize(NSSize::new(860.0, 640.0));
        window.center();
        // NSWindow defaults to isReleasedWhenClosed = true. OpenPad keeps a
        // Retained handle and later messages the window from notification
        // callbacks, so AppKit must not release it on close.
        unsafe {
            window.setReleasedWhenClosed(RETAINED_WINDOW_RELEASED_WHEN_CLOSED);
        }
        if let Some(handler) = gui_handler(mtm) {
            window.setDelegate(Some(objc2::runtime::ProtocolObject::from_ref(&*handler)));
        }

        let shell = NSVisualEffectView::initWithFrame(NSVisualEffectView::alloc(mtm), rect);
        shell.setMaterial(NSVisualEffectMaterial::Sidebar);
        shell.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
        shell.setState(NSVisualEffectState::FollowsWindowActiveState);
        let shell_view: &NSView = &shell;
        window.setContentView(Some(shell_view));
        Self {
            window,
            shell,
            pane: SettingsPane::Draw,
            selected_region: EdgeRegion::Right,
        }
    }

    fn rebuild(&mut self) {
        let mtm = self.shell.mtm();
        let shell_view: &NSView = &self.shell;
        let bounds = shell_view.bounds();
        shell_view.setSubviews(&objc2_foundation::NSArray::new());

        self.build_nav(mtm, bounds);
        match self.pane {
            SettingsPane::Draw => self.build_draw(mtm, bounds),
            SettingsPane::Trackpad => self.build_trackpad(mtm, bounds),
            SettingsPane::Settings => self.build_settings(mtm, bounds),
        }
    }

    fn content_top(bounds: NSRect) -> f64 {
        bounds.size.height - TITLEBAR - 8.0
    }

    fn build_nav(&self, mtm: MainThreadMarker, bounds: NSRect) {
        let width = 312.0;
        let nav = NSSegmentedControl::initWithFrame(
            NSSegmentedControl::alloc(mtm),
            NSRect::new(
                NSPoint::new((bounds.size.width - width) / 2.0, bounds.size.height - 42.0),
                NSSize::new(width, 28.0),
            ),
        );
        nav.setSegmentCount(3);
        nav.setTrackingMode(objc2_app_kit::NSSegmentSwitchTracking::SelectOne);
        nav.setSegmentStyle(objc2_app_kit::NSSegmentStyle::Rounded);
        for (index, pane) in SettingsPane::ALL.iter().enumerate() {
            nav.setLabel_forSegment(&NSString::from_str(pane.title()), index as isize);
            nav.setWidth_forSegment(100.0, index as isize);
            if let Some(image) = symbol(pane.symbol(), pane.title()) {
                nav.setImage_forSegment(Some(&image), index as isize);
            }
        }
        nav.setSelectedSegment(self.pane.index() as isize);
        unsafe {
            if let Some(target) = handler(mtm) {
                nav.setTarget(Some(target));
            }
            nav.setAction(Some(sel!(selectPane:)));
        }
        let nav_view: &NSView = &nav;
        self.shell.addSubview(nav_view);
    }

    fn build_draw(&self, mtm: MainThreadMarker, bounds: NSRect) {
        let snap = app::snapshot();
        let top = Self::content_top(bounds);
        let left_w = 400.0;
        let right_x = PAD + left_w + 16.0;
        let right_w = bounds.size.width - right_x - PAD;
        let card_h = top - PAD;

        let status = card(mtm, PAD, PAD, left_w, card_h);
        self.shell.addSubview(&status);

        let title = label(
            mtm,
            20.0,
            card_h - 42.0,
            left_w - 40.0,
            28.0,
            "Draw",
            22.0,
            true,
        );
        status.addSubview(&title);

        let state = pad_status_title(snap.paused, snap.pad_active);
        let state_label = label(
            mtm,
            20.0,
            card_h - 86.0,
            left_w - 40.0,
            34.0,
            state,
            28.0,
            true,
        );
        status.addSubview(&state_label);

        let detail = wrapping_label(
            mtm,
            20.0,
            card_h - 148.0,
            left_w - 40.0,
            52.0,
            &pad_status_detail(
                snap.paused,
                snap.pad_active,
                &snap.trigger_name,
                &snap.trigger_mode,
            ),
            13.0,
        );
        status.addSubview(&detail);

        let toggle_title = if snap.paused {
            "Resume OpenPad"
        } else {
            "Pause OpenPad"
        };
        let toggle = push_button(
            mtm,
            20.0,
            card_h - 196.0,
            left_w - 40.0,
            34.0,
            toggle_title,
            sel!(togglePaused:),
            Some(if snap.paused {
                "play.fill"
            } else {
                "pause.fill"
            }),
        );
        status.addSubview(&toggle);

        let pill = permission_pill(snap.permission);
        let pill_view = pill_badge(
            mtm,
            20.0,
            card_h - 244.0,
            168.0,
            26.0,
            pill.label,
            pill.granted,
        );
        status.addSubview(&pill_view);
        if !snap.permission {
            let grant = push_button(
                mtm,
                196.0,
                card_h - 246.0,
                left_w - 216.0,
                28.0,
                "Open Settings",
                sel!(requestPermission:),
                Some("lock.open"),
            );
            status.addSubview(&grant);
            let help = wrapping_label(
                mtm,
                20.0,
                card_h - 310.0,
                left_w - 40.0,
                52.0,
                crate::macos::permissions::guidance(),
                11.0,
            );
            status.addSubview(&help);
        } else {
            let live = label(
                mtm,
                196.0,
                card_h - 244.0,
                left_w - 216.0,
                22.0,
                &format!(
                    "Tap {}  ·  Trackpad {}",
                    if snap.tap { "Live" } else { "Idle" },
                    if snap.trackpad { "Ready" } else { "Missing" }
                ),
                12.0,
                false,
            );
            status.addSubview(&live);
        }

        let layout_line = wrapping_label(
            mtm,
            20.0,
            118.0,
            left_w - 40.0,
            36.0,
            &format!(
                "Preset: {}    Live pad: {}    Shapes: {}",
                snap.default_layout_name, snap.layout_name, snap.shapes
            ),
            12.0,
        );
        status.addSubview(&layout_line);
        let clutch = wrapping_label(
            mtm,
            20.0,
            78.0,
            left_w - 40.0,
            36.0,
            clutching_detail(),
            12.0,
        );
        status.addSubview(&clutch);
        let freeze = switch_row(
            mtm,
            20.0,
            44.0,
            left_w - 40.0,
            "Freeze cursor while active",
            snap.freeze,
            sel!(toggleFreeze:),
        );
        status.addSubview(&freeze.0);
        status.addSubview(&freeze.1);

        let controls = card(mtm, right_x, PAD, right_w, card_h);
        self.shell.addSubview(&controls);
        let heading = label(
            mtm,
            16.0,
            card_h - 38.0,
            right_w - 32.0,
            22.0,
            "Pad controls",
            15.0,
            true,
        );
        controls.addSubview(&heading);

        let mut y = card_h - 72.0;
        controls.addSubview(&caption(mtm, 16.0, y, 120.0, "Trigger"));
        let trigger = popup(mtm, 140.0, y - 4.0, right_w - 156.0, sel!(chooseTrigger:));
        for key in ModifierKey::ALL {
            trigger.addItemWithTitle(&NSString::from_str(key.display_name()));
        }
        if let Some(index) = ModifierKey::ALL
            .iter()
            .position(|key| key.display_name() == snap.trigger_name)
        {
            trigger.selectItemAtIndex(index as isize);
        }
        controls.addSubview(&trigger);
        y -= 36.0;

        controls.addSubview(&caption(mtm, 16.0, y, 120.0, "Mode"));
        let mode = NSSegmentedControl::initWithFrame(
            NSSegmentedControl::alloc(mtm),
            NSRect::new(
                NSPoint::new(140.0, y - 4.0),
                NSSize::new(right_w - 156.0, 24.0),
            ),
        );
        mode.setSegmentCount(2);
        mode.setTrackingMode(objc2_app_kit::NSSegmentSwitchTracking::SelectOne);
        mode.setLabel_forSegment(&NSString::from_str("Hold"), 0);
        mode.setLabel_forSegment(&NSString::from_str("Toggle"), 1);
        mode.setSelectedSegment(if snap.trigger_mode == "Toggle" { 1 } else { 0 });
        unsafe {
            if let Some(target) = handler(mtm) {
                mode.setTarget(Some(target));
            }
            mode.setAction(Some(sel!(chooseMode:)));
        }
        controls.addSubview(&mode);
        y -= 36.0;

        let haptics = switch_row(
            mtm,
            16.0,
            y,
            right_w - 32.0,
            "Haptic ticks",
            snap.haptics,
            sel!(toggleHaptics:),
        );
        controls.addSubview(&haptics.0);
        controls.addSubview(&haptics.1);
        y -= 32.0;

        controls.addSubview(&caption(mtm, 16.0, y, 120.0, "HUD"));
        let hud = NSSegmentedControl::initWithFrame(
            NSSegmentedControl::alloc(mtm),
            NSRect::new(
                NSPoint::new(140.0, y - 4.0),
                NSSize::new(right_w - 156.0, 24.0),
            ),
        );
        hud.setSegmentCount(3);
        hud.setTrackingMode(objc2_app_kit::NSSegmentSwitchTracking::SelectOne);
        hud.setLabel_forSegment(&NSString::from_str("Full"), 0);
        hud.setLabel_forSegment(&NSString::from_str("Minimal"), 1);
        hud.setLabel_forSegment(&NSString::from_str("Off"), 2);
        hud.setSelectedSegment(match snap.hud.as_str() {
            "Minimal Indicator" => 1,
            "Off" => 2,
            _ => 0,
        });
        unsafe {
            if let Some(target) = handler(mtm) {
                hud.setTarget(Some(target));
            }
            hud.setAction(Some(sel!(chooseHud:)));
        }
        controls.addSubview(&hud);
        y -= 40.0;

        controls.addSubview(&caption(mtm, 16.0, y, right_w - 32.0, "Hold-to-pad zones"));
        y -= 30.0;
        for (title, on, action) in [
            ("Left slider", snap.left_enabled, sel!(toggleLeft:)),
            ("Right slider", snap.right_enabled, sel!(toggleRight:)),
            ("Bottom slider", snap.bottom_enabled, sel!(toggleBottom:)),
            ("Top button", snap.top_enabled, sel!(toggleTop:)),
            ("Draw pad", snap.draw_enabled, sel!(toggleDraw:)),
        ] {
            let row = switch_row(mtm, 16.0, y, right_w - 32.0, title, on, action);
            controls.addSubview(&row.0);
            controls.addSubview(&row.1);
            y -= 28.0;
        }

        y -= 6.0;
        controls.addSubview(&caption(
            mtm,
            16.0,
            y,
            right_w - 32.0,
            &format!("Top button  ·  {}", snap.top_button),
        ));
        y -= 32.0;
        let play = push_button(
            mtm,
            16.0,
            y,
            (right_w - 40.0) / 2.0,
            26.0,
            "Play/Pause",
            sel!(buttonPlay:),
            Some("playpause.fill"),
        );
        let mission = push_button(
            mtm,
            24.0 + (right_w - 40.0) / 2.0,
            y,
            (right_w - 40.0) / 2.0,
            26.0,
            "Mission Control",
            sel!(buttonMission:),
            Some("rectangle.3.group"),
        );
        controls.addSubview(&play);
        controls.addSubview(&mission);
        y -= 34.0;
        let test = push_button(
            mtm,
            16.0,
            y,
            (right_w - 40.0) / 2.0,
            26.0,
            "Test Play/Pause",
            sel!(testPlayPause:),
            None,
        );
        let add = push_button(
            mtm,
            24.0 + (right_w - 40.0) / 2.0,
            y,
            (right_w - 40.0) / 2.0,
            26.0,
            "Add Top Button",
            sel!(addButton:),
            None,
        );
        controls.addSubview(&test);
        controls.addSubview(&add);
        y -= 40.0;

        controls.addSubview(&caption(mtm, 16.0, y, 120.0, "Preset"));
        let preset = popup(mtm, 140.0, y - 4.0, right_w - 156.0, sel!(choosePreset:));
        for title in &snap.preset_titles {
            preset.addItemWithTitle(&NSString::from_str(title));
        }
        if snap.preset_index < snap.preset_titles.len() {
            preset.selectItemAtIndex(snap.preset_index as isize);
        }
        controls.addSubview(&preset);
        y -= 36.0;
        let save = push_button(
            mtm,
            16.0,
            y,
            (right_w - 40.0) / 2.0,
            26.0,
            "Save Custom",
            sel!(saveCustom:),
            None,
        );
        let shapes = push_button(
            mtm,
            24.0 + (right_w - 40.0) / 2.0,
            y,
            (right_w - 40.0) / 2.0,
            26.0,
            "Restore Shapes",
            sel!(restoreShapes:),
            None,
        );
        controls.addSubview(&save);
        controls.addSubview(&shapes);
        let _ = snap.draw;
    }

    fn build_trackpad(&self, mtm: MainThreadMarker, bounds: NSRect) {
        let snap = app::snapshot();
        let top = Self::content_top(bounds);
        let card_h = top - PAD;
        let left_w = 430.0;
        let right_x = PAD + left_w + 16.0;
        let right_w = bounds.size.width - right_x - PAD;

        let left = card(mtm, PAD, PAD, left_w, card_h);
        self.shell.addSubview(&left);
        left.addSubview(&label(
            mtm,
            16.0,
            card_h - 38.0,
            left_w - 32.0,
            22.0,
            "Edges & Corners",
            18.0,
            true,
        ));
        left.addSubview(&wrapping_label(
            mtm,
            16.0,
            card_h - 78.0,
            left_w - 32.0,
            36.0,
            "Always-on Brink-style sliders and corner double-taps. They stay quiet while the hold-to-pad mode is active.",
            12.0,
        ));

        let enable = switch_row(
            mtm,
            16.0,
            card_h - 112.0,
            left_w - 32.0,
            "Enable edge & corner gestures",
            snap.edge_enabled,
            sel!(toggleEdges:),
        );
        left.addSubview(&enable.0);
        left.addSubview(&enable.1);

        let diagram_area_h = (card_h - 250.0).max(248.0);
        let diagram = TrackpadDiagramView::create(
            mtm,
            NSRect::new(
                NSPoint::new(16.0, 92.0),
                NSSize::new(left_w - 32.0, diagram_area_h),
            ),
            snap.edge_settings.clone(),
            self.selected_region,
            snap.edge_enabled,
            [
                snap.corner_top_left.clone(),
                snap.corner_top_right.clone(),
                snap.corner_bottom_left.clone(),
                snap.corner_bottom_right.clone(),
            ],
        );
        let diagram_view: &NSView = &diagram;
        left.addSubview(diagram_view);

        let steppers = openpad_core::edge_stepper_layout(left_w);
        left.addSubview(&caption(
            mtm,
            steppers.edge_label_x,
            56.0,
            steppers.edge_label_w,
            &format!("Edge width  {:.2}", snap.edge_width),
        ));
        left.addSubview(&push_button(
            mtm,
            steppers.edge_minus_x,
            steppers.row_y,
            steppers.button_w,
            24.0,
            "−",
            sel!(edgeWidthDown:),
            None,
        ));
        left.addSubview(&push_button(
            mtm,
            steppers.edge_plus_x,
            steppers.row_y,
            steppers.button_w,
            24.0,
            "+",
            sel!(edgeWidthUp:),
            None,
        ));
        left.addSubview(&caption(
            mtm,
            steppers.sensitivity_label_x,
            56.0,
            steppers.sensitivity_label_w,
            &format!("Sensitivity  {:.2}", snap.edge_sensitivity),
        ));
        left.addSubview(&push_button(
            mtm,
            steppers.sensitivity_minus_x,
            steppers.row_y,
            steppers.button_w,
            24.0,
            "−",
            sel!(edgeSensDown:),
            None,
        ));
        left.addSubview(&push_button(
            mtm,
            steppers.sensitivity_plus_x,
            steppers.row_y,
            steppers.button_w,
            24.0,
            "+",
            sel!(edgeSensUp:),
            None,
        ));
        left.addSubview(&caption(
            mtm,
            16.0,
            22.0,
            left_w - 32.0,
            &format!(
                "Active: {} · L {} · R {} · T {} · B {}",
                if snap.edge_enabled { "On" } else { "Off" },
                snap.edge_left,
                snap.edge_right,
                snap.edge_top,
                snap.edge_bottom
            ),
        ));

        let right = card(mtm, right_x, PAD, right_w, card_h);
        self.shell.addSubview(&right);
        let region = if self.selected_region == EdgeRegion::None {
            EdgeRegion::Right
        } else {
            self.selected_region
        };
        right.addSubview(&label(
            mtm,
            16.0,
            card_h - 38.0,
            right_w - 32.0,
            22.0,
            region.display_name(),
            18.0,
            true,
        ));

        let action_text = if region.is_corner() {
            match region {
                EdgeRegion::TopLeft => snap.corner_top_left.clone(),
                EdgeRegion::TopRight => snap.corner_top_right.clone(),
                EdgeRegion::BottomLeft => snap.corner_bottom_left.clone(),
                EdgeRegion::BottomRight => snap.corner_bottom_right.clone(),
                _ => "None".into(),
            }
        } else {
            match region {
                EdgeRegion::Left => snap.edge_left.clone(),
                EdgeRegion::Right => snap.edge_right.clone(),
                EdgeRegion::Top => snap.edge_top.clone(),
                EdgeRegion::Bottom => snap.edge_bottom.clone(),
                _ => edge_slider_label(region).to_string(),
            }
        };
        right.addSubview(&wrapping_label(
            mtm,
            16.0,
            card_h - 92.0,
            right_w - 32.0,
            44.0,
            &if region.is_corner() {
                format!("Double-tap action: {action_text}")
            } else {
                format!("Slide action: {action_text}")
            },
            13.0,
        ));

        if region.is_corner() {
            let cycle_sel = match region {
                EdgeRegion::TopLeft => sel!(cycleTopLeft:),
                EdgeRegion::TopRight => sel!(cycleTopRight:),
                EdgeRegion::BottomLeft => sel!(cycleBottomLeft:),
                _ => sel!(cycleBottomRight:),
            };
            right.addSubview(&push_button(
                mtm,
                16.0,
                card_h - 132.0,
                right_w - 32.0,
                30.0,
                "Cycle Corner Action",
                cycle_sel,
                Some("arrow.triangle.2.circlepath"),
            ));
        } else {
            let cycle_sel = match region {
                EdgeRegion::Left => sel!(cycleLeftEdge:),
                EdgeRegion::Top => sel!(cycleTopEdge:),
                EdgeRegion::Bottom => sel!(cycleBottomEdge:),
                _ => sel!(cycleRightEdge:),
            };
            right.addSubview(&push_button(
                mtm,
                16.0,
                card_h - 132.0,
                right_w - 32.0,
                30.0,
                "Cycle Edge Binding",
                cycle_sel,
                Some("arrow.triangle.2.circlepath"),
            ));
        }

        let mut y = card_h - 188.0;
        right.addSubview(&caption(
            mtm,
            16.0,
            y,
            right_w - 32.0,
            "Hold-to-pad slider bindings",
        ));
        y -= 34.0;
        right.addSubview(&caption(
            mtm,
            16.0,
            y,
            right_w - 32.0,
            &format!("Left  ·  {}", snap.left_binding),
        ));
        y -= 30.0;
        right.addSubview(&push_button(
            mtm,
            16.0,
            y,
            (right_w - 40.0) / 3.0,
            24.0,
            "Volume",
            sel!(leftVolume:),
            None,
        ));
        right.addSubview(&push_button(
            mtm,
            20.0 + (right_w - 40.0) / 3.0,
            y,
            (right_w - 40.0) / 3.0,
            24.0,
            "Brightness",
            sel!(leftBrightness:),
            None,
        ));
        right.addSubview(&push_button(
            mtm,
            24.0 + 2.0 * (right_w - 40.0) / 3.0,
            y,
            (right_w - 40.0) / 3.0,
            24.0,
            "Cycle",
            sel!(cycleLeftBinding:),
            None,
        ));
        y -= 36.0;
        right.addSubview(&caption(
            mtm,
            16.0,
            y,
            right_w - 32.0,
            &format!("Right  ·  {}", snap.right_binding),
        ));
        y -= 30.0;
        right.addSubview(&push_button(
            mtm,
            16.0,
            y,
            (right_w - 40.0) / 3.0,
            24.0,
            "Volume",
            sel!(rightVolume:),
            None,
        ));
        right.addSubview(&push_button(
            mtm,
            20.0 + (right_w - 40.0) / 3.0,
            y,
            (right_w - 40.0) / 3.0,
            24.0,
            "Brightness",
            sel!(rightBrightness:),
            None,
        ));
        right.addSubview(&push_button(
            mtm,
            24.0 + 2.0 * (right_w - 40.0) / 3.0,
            y,
            (right_w - 40.0) / 3.0,
            24.0,
            "Cycle",
            sel!(cycleRightBinding:),
            None,
        ));
        y -= 36.0;
        right.addSubview(&caption(
            mtm,
            16.0,
            y,
            right_w - 32.0,
            &format!("Bottom  ·  {}", snap.bottom_binding),
        ));
        y -= 30.0;
        right.addSubview(&push_button(
            mtm,
            16.0,
            y,
            right_w - 32.0,
            24.0,
            "Cycle Bottom Binding",
            sel!(cycleBottomBinding:),
            None,
        ));
        right.addSubview(&wrapping_label(
            mtm,
            16.0,
            16.0,
            right_w - 32.0,
            56.0,
            "A tap that starts on an edge still clicks normally. Only a slide that begins in the thin edge strip captures the pointer.",
            11.0,
        ));
    }

    fn build_settings(&self, mtm: MainThreadMarker, bounds: NSRect) {
        let snap = app::snapshot();
        let top = Self::content_top(bounds);
        let card_h = top - PAD;
        let width = bounds.size.width - PAD * 2.0;
        let panel = card(mtm, PAD, PAD, width, card_h);
        self.shell.addSubview(&panel);

        panel.addSubview(&label(
            mtm,
            20.0,
            card_h - 40.0,
            width - 40.0,
            24.0,
            "Settings & Updates",
            20.0,
            true,
        ));

        let login = switch_row(
            mtm,
            20.0,
            card_h - 84.0,
            400.0,
            "Launch at login",
            snap.login,
            sel!(toggleLogin:),
        );
        panel.addSubview(&login.0);
        panel.addSubview(&login.1);

        let menu_bar = switch_row(
            mtm,
            20.0,
            card_h - 116.0,
            400.0,
            "Menu bar only when closed",
            snap.close == "Menu Bar Only",
            sel!(toggleMenuBar:),
        );
        panel.addSubview(&menu_bar.0);
        panel.addSubview(&menu_bar.1);

        let updates = switch_row(
            mtm,
            20.0,
            card_h - 148.0,
            400.0,
            "Check for updates automatically",
            snap.check_for_updates,
            sel!(toggleUpdates:),
        );
        panel.addSubview(&updates.0);
        panel.addSubview(&updates.1);

        panel.addSubview(&caption(
            mtm,
            20.0,
            card_h - 188.0,
            200.0,
            "OpenSuite config",
        ));
        panel.addSubview(&label(
            mtm,
            20.0,
            card_h - 212.0,
            width - 40.0,
            20.0,
            OPENSUITE_CONFIG_DISPLAY,
            13.0,
            false,
        ));
        panel.addSubview(&wrapping_label(
            mtm,
            20.0,
            card_h - 252.0,
            width - 40.0,
            32.0,
            "If this file exists, OpenPad overlays the shared OpenSuite keys and otherwise keeps local settings.",
            12.0,
        ));

        let badge = pill_badge(
            mtm,
            width - 168.0,
            card_h - 40.0,
            140.0,
            24.0,
            &format!("Version {}", snap.version),
            true,
        );
        panel.addSubview(&badge);

        panel.addSubview(&push_button(
            mtm,
            20.0,
            card_h - 300.0,
            200.0,
            30.0,
            "Check for Updates",
            sel!(checkUpdates:),
            Some("arrow.triangle.2.circlepath"),
        ));
        panel.addSubview(&label(
            mtm,
            232.0,
            card_h - 296.0,
            width - 260.0,
            22.0,
            &snap.update_status,
            13.0,
            false,
        ));

        panel.addSubview(&push_button(
            mtm,
            20.0,
            card_h - 344.0,
            140.0,
            28.0,
            "Export Config",
            sel!(exportConfig:),
            None,
        ));
        panel.addSubview(&push_button(
            mtm,
            168.0,
            card_h - 344.0,
            140.0,
            28.0,
            "Import Config",
            sel!(importConfig:),
            None,
        ));
        panel.addSubview(&push_button(
            mtm,
            316.0,
            card_h - 344.0,
            160.0,
            28.0,
            "Reset to Defaults",
            sel!(resetDefaults:),
            None,
        ));
        panel.addSubview(&push_button(
            mtm,
            484.0,
            card_h - 344.0,
            150.0,
            28.0,
            "Clear Activity Log",
            sel!(clearLog:),
            None,
        ));
        panel.addSubview(&push_button(
            mtm,
            642.0,
            card_h - 344.0,
            160.0,
            28.0,
            "Recheck Permission",
            sel!(recheckPermission:),
            None,
        ));

        let rules = if snap.rules.is_empty() {
            "Layouts follow the frontmost app and fall back to the default layout.".into()
        } else {
            snap.rules.replace('\n', "   ")
        };
        panel.addSubview(&wrapping_label(
            mtm,
            20.0,
            card_h - 400.0,
            width - 40.0,
            36.0,
            &format!("{}  {}", crate::macos::permissions::guidance(), rules),
            12.0,
        ));

        let log = if snap.log.is_empty() {
            "No recent activity.".into()
        } else {
            snap.log.clone()
        };
        panel.addSubview(&wrapping_label(
            mtm,
            20.0,
            20.0,
            width - 40.0,
            120.0,
            &log,
            11.0,
        ));
        let _ = snap.memory_mb;
    }
}

fn card(mtm: MainThreadMarker, x: f64, y: f64, w: f64, h: f64) -> Retained<NSView> {
    let view = NSView::initWithFrame(
        NSView::alloc(mtm),
        NSRect::new(NSPoint::new(x, y), NSSize::new(w, h)),
    );
    style_card(&view);
    view
}

fn style_card(view: &NSView) {
    view.setWantsLayer(true);
    unsafe {
        let layer: Option<Retained<AnyObject>> = msg_send![view, layer];
        let Some(layer) = layer else { return };
        let _: () = msg_send![&layer, setCornerRadius: 14.0];
        let _: () = msg_send![&layer, setBorderWidth: 1.0];
        let _: () = msg_send![&layer, setMasksToBounds: true];
        let fill = NSColor::controlBackgroundColor().colorWithAlphaComponent(0.55);
        let border = NSColor::separatorColor().colorWithAlphaComponent(0.7);
        let _: () = msg_send![&layer, setBackgroundColor: &*fill.CGColor()];
        let _: () = msg_send![&layer, setBorderColor: &*border.CGColor()];
    }
}

fn label(
    mtm: MainThreadMarker,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    text: &str,
    size: f64,
    semibold: bool,
) -> Retained<NSTextField> {
    let field = NSTextField::initWithFrame(
        NSTextField::alloc(mtm),
        NSRect::new(NSPoint::new(x, y), NSSize::new(w, h)),
    );
    field.setStringValue(&NSString::from_str(text));
    field.setEditable(false);
    field.setBordered(false);
    field.setDrawsBackground(false);
    field.setTextColor(Some(&NSColor::labelColor()));
    let weight = unsafe {
        if semibold {
            objc2_app_kit::NSFontWeightSemibold
        } else {
            objc2_app_kit::NSFontWeightRegular
        }
    };
    let font = if size >= 20.0 {
        NSFont::monospacedDigitSystemFontOfSize_weight(size, weight)
    } else {
        NSFont::systemFontOfSize_weight(size, weight)
    };
    field.setFont(Some(&font));
    field
}

fn wrapping_label(
    mtm: MainThreadMarker,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    text: &str,
    size: f64,
) -> Retained<NSTextField> {
    let field = label(mtm, x, y, w, h, text, size, false);
    field.setTextColor(Some(&NSColor::secondaryLabelColor()));
    unsafe {
        let _: () = msg_send![&field, setMaximumNumberOfLines: 0isize];
        let cell: Option<Retained<AnyObject>> = msg_send![&field, cell];
        if let Some(cell) = cell {
            let _: () = msg_send![&cell, setWraps: true];
            let _: () = msg_send![&cell, setScrollable: false];
        }
    }
    field
}

fn caption(mtm: MainThreadMarker, x: f64, y: f64, w: f64, text: &str) -> Retained<NSTextField> {
    let field = label(mtm, x, y, w, 18.0, text, 12.0, false);
    field.setTextColor(Some(&NSColor::secondaryLabelColor()));
    field
}

fn push_button(
    mtm: MainThreadMarker,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    title: &str,
    action: objc2::runtime::Sel,
    symbol_name: Option<&str>,
) -> Retained<NSButton> {
    let button = NSButton::initWithFrame(
        NSButton::alloc(mtm),
        NSRect::new(NSPoint::new(x, y), NSSize::new(w, h)),
    );
    button.setTitle(&NSString::from_str(title));
    button.setBezelStyle(objc2_app_kit::NSBezelStyle::Push);
    if let Some(name) = symbol_name {
        if let Some(image) = symbol(name, title) {
            button.setImage(Some(&image));
            button.setImagePosition(objc2_app_kit::NSCellImagePosition::ImageLeading);
        }
    }
    unsafe {
        if let Some(target) = handler(mtm) {
            button.setTarget(Some(target));
        }
        button.setAction(Some(action));
    }
    button
}

fn switch_row(
    mtm: MainThreadMarker,
    x: f64,
    y: f64,
    w: f64,
    title: &str,
    on: bool,
    action: objc2::runtime::Sel,
) -> (Retained<NSTextField>, Retained<NSSwitch>) {
    let text = label(mtm, x, y, w - 60.0, 22.0, title, 13.0, false);
    let toggle = NSSwitch::initWithFrame(
        NSSwitch::alloc(mtm),
        NSRect::new(NSPoint::new(x + w - 54.0, y - 2.0), NSSize::new(54.0, 24.0)),
    );
    toggle.setState(if on {
        objc2_app_kit::NSControlStateValueOn
    } else {
        objc2_app_kit::NSControlStateValueOff
    });
    unsafe {
        if let Some(target) = handler(mtm) {
            toggle.setTarget(Some(target));
        }
        toggle.setAction(Some(action));
    }
    (text, toggle)
}

fn popup(
    mtm: MainThreadMarker,
    x: f64,
    y: f64,
    w: f64,
    action: objc2::runtime::Sel,
) -> Retained<NSPopUpButton> {
    let button = NSPopUpButton::initWithFrame_pullsDown(
        NSPopUpButton::alloc(mtm),
        NSRect::new(NSPoint::new(x, y), NSSize::new(w, 26.0)),
        false,
    );
    unsafe {
        if let Some(target) = handler(mtm) {
            button.setTarget(Some(target));
        }
        button.setAction(Some(action));
    }
    button
}

fn pill_badge(
    mtm: MainThreadMarker,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    text: &str,
    positive: bool,
) -> Retained<NSView> {
    let view = NSView::initWithFrame(
        NSView::alloc(mtm),
        NSRect::new(NSPoint::new(x, y), NSSize::new(w, h)),
    );
    view.setWantsLayer(true);
    unsafe {
        let layer: Option<Retained<AnyObject>> = msg_send![&view, layer];
        if let Some(layer) = layer {
            let _: () = msg_send![&layer, setCornerRadius: h / 2.0];
            let color = if positive {
                NSColor::systemGreenColor()
            } else {
                NSColor::systemOrangeColor()
            };
            let fill = color.colorWithAlphaComponent(0.18);
            let _: () = msg_send![&layer, setBackgroundColor: &*fill.CGColor()];
        }
    }
    let field = label(mtm, 8.0, 3.0, w - 16.0, h - 6.0, text, 11.0, true);
    let pill_color = if positive {
        NSColor::systemGreenColor()
    } else {
        NSColor::systemOrangeColor()
    };
    field.setTextColor(Some(&pill_color));
    view.addSubview(&field);
    view
}

fn symbol(name: &str, description: &str) -> Option<Retained<NSImage>> {
    NSImage::imageWithSystemSymbolName_accessibilityDescription(
        &NSString::from_str(name),
        Some(&NSString::from_str(description)),
    )
}

pub struct HandlerIvars;

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = HandlerIvars]
    pub struct GuiHandler;

    unsafe impl NSObjectProtocol for GuiHandler {}

    unsafe impl NSWindowDelegate for GuiHandler {
        #[unsafe(method(windowWillClose:))]
        fn window_will_close(&self, _notification: &NSNotification) {
            crate::macos::safety::guard("windowWillClose", on_settings_window_closed);
        }
    }

    impl GuiHandler {
        #[unsafe(method(refreshWindow:))]
        fn refresh_window(&self, _sender: &AnyObject) {
            crate::macos::safety::guard("refreshWindow", refresh_if_visible);
        }

        #[unsafe(method(selectPane:))]
        fn select_pane(&self, sender: &NSSegmentedControl) {
            let tag = sender.selectedSegment() as usize;
            crate::macos::safety::guard("selectPane", || {
                WINDOW.with(|cell| {
                    if let Ok(mut slot) = cell.try_borrow_mut() {
                        if let Some(ui) = slot.as_mut() {
                            ui.pane = SettingsPane::from_index(tag);
                            if should_refresh_visible_window(true, window_is_visible(&ui.window)) {
                                ui.rebuild();
                            }
                        }
                    }
                });
            });
        }

        #[unsafe(method(chooseTrigger:))]
        fn choose_trigger(&self, sender: &NSPopUpButton) {
            let index = sender.indexOfSelectedItem() as usize;
            crate::macos::safety::guard("chooseTrigger", || app::set_trigger_index(index));
        }

        #[unsafe(method(chooseMode:))]
        fn choose_mode(&self, sender: &NSSegmentedControl) {
            let mode = if sender.selectedSegment() == 1 {
                TriggerMode::Toggle
            } else {
                TriggerMode::Hold
            };
            crate::macos::safety::guard("chooseMode", || app::set_trigger_mode(mode));
        }

        #[unsafe(method(chooseHud:))]
        fn choose_hud(&self, sender: &NSSegmentedControl) {
            let mode = match sender.selectedSegment() {
                1 => HUDMode::Minimal,
                2 => HUDMode::Off,
                _ => HUDMode::FullPad,
            };
            crate::macos::safety::guard("chooseHud", || app::set_hud(mode));
        }

        #[unsafe(method(choosePreset:))]
        fn choose_preset(&self, sender: &NSPopUpButton) {
            let index = sender.indexOfSelectedItem() as usize;
            crate::macos::safety::guard("choosePreset", || app::apply_preset_index(index));
        }

        #[unsafe(method(togglePaused:))]
        fn toggle_paused(&self, _sender: &AnyObject) { crate::macos::safety::guard("togglePaused", app::toggle_paused); }

        #[unsafe(method(requestPermission:))]
        fn request_permission(&self, _sender: &AnyObject) { crate::macos::safety::guard("requestPermission", app::request_permission); }

        #[unsafe(method(recheckPermission:))]
        fn recheck_permission(&self, _sender: &AnyObject) { crate::macos::safety::guard("recheckPermission", app::recheck_permission); }

        #[unsafe(method(testPlayPause:))]
        fn test_play(&self, _sender: &AnyObject) { crate::macos::safety::guard("testPlayPause", || app::test_action(PadAction::PlayPause)); }

        #[unsafe(method(toggleLeft:))]
        fn toggle_left(&self, _sender: &AnyObject) { crate::macos::safety::guard("toggleLeft", || app::toggle_zone(|z| z.left_edge = !z.left_edge)); }
        #[unsafe(method(toggleRight:))]
        fn toggle_right(&self, _sender: &AnyObject) { crate::macos::safety::guard("toggleRight", || app::toggle_zone(|z| z.right_edge = !z.right_edge)); }
        #[unsafe(method(toggleBottom:))]
        fn toggle_bottom(&self, _sender: &AnyObject) { crate::macos::safety::guard("toggleBottom", || app::toggle_zone(|z| z.bottom_edge = !z.bottom_edge)); }
        #[unsafe(method(toggleTop:))]
        fn toggle_top(&self, _sender: &AnyObject) { crate::macos::safety::guard("toggleTop", || app::toggle_zone(|z| z.top_buttons = !z.top_buttons)); }
        #[unsafe(method(toggleDraw:))]
        fn toggle_draw(&self, _sender: &AnyObject) { crate::macos::safety::guard("toggleDraw", || app::toggle_zone(|z| z.middle_draw = !z.middle_draw)); }

        #[unsafe(method(leftVolume:))]
        fn left_volume(&self, _sender: &AnyObject) { crate::macos::safety::guard("leftVolume", || app::set_left_binding(openpad_core::SliderBinding::Volume)); }
        #[unsafe(method(leftBrightness:))]
        fn left_brightness(&self, _sender: &AnyObject) { crate::macos::safety::guard("leftBrightness", || app::set_left_binding(openpad_core::SliderBinding::DisplayBrightness)); }
        #[unsafe(method(rightVolume:))]
        fn right_volume(&self, _sender: &AnyObject) { crate::macos::safety::guard("rightVolume", || app::set_right_binding(openpad_core::SliderBinding::Volume)); }
        #[unsafe(method(rightBrightness:))]
        fn right_brightness(&self, _sender: &AnyObject) { crate::macos::safety::guard("rightBrightness", || app::set_right_binding(openpad_core::SliderBinding::DisplayBrightness)); }
        #[unsafe(method(cycleLeftBinding:))]
        fn cycle_left(&self, _sender: &AnyObject) { crate::macos::safety::guard("cycleLeftBinding", app::cycle_left_binding); }
        #[unsafe(method(cycleRightBinding:))]
        fn cycle_right(&self, _sender: &AnyObject) { crate::macos::safety::guard("cycleRightBinding", app::cycle_right_binding); }
        #[unsafe(method(cycleBottomBinding:))]
        fn cycle_bottom(&self, _sender: &AnyObject) { crate::macos::safety::guard("cycleBottomBinding", app::cycle_bottom_binding); }
        #[unsafe(method(buttonPlay:))]
        fn button_play(&self, _sender: &AnyObject) { crate::macos::safety::guard("buttonPlay", || app::set_top_action(PadAction::PlayPause, "Play/Pause")); }
        #[unsafe(method(buttonMission:))]
        fn button_mission(&self, _sender: &AnyObject) { crate::macos::safety::guard("buttonMission", || app::set_top_action(PadAction::MissionControl, "Mission")); }
        #[unsafe(method(addButton:))]
        fn add_button(&self, _sender: &AnyObject) { crate::macos::safety::guard("addButton", app::add_button); }

        #[unsafe(method(toggleEdges:))]
        fn toggle_edges(&self, _sender: &AnyObject) { crate::macos::safety::guard("toggleEdges", app::toggle_edge_gestures); }
        #[unsafe(method(edgeWidthDown:))]
        fn edge_width_down(&self, _sender: &AnyObject) { crate::macos::safety::guard("edgeWidthDown", || app::nudge_edge_width(-0.01)); }
        #[unsafe(method(edgeWidthUp:))]
        fn edge_width_up(&self, _sender: &AnyObject) { crate::macos::safety::guard("edgeWidthUp", || app::nudge_edge_width(0.01)); }
        #[unsafe(method(edgeSensDown:))]
        fn edge_sens_down(&self, _sender: &AnyObject) { crate::macos::safety::guard("edgeSensDown", || app::nudge_edge_sensitivity(-0.25)); }
        #[unsafe(method(edgeSensUp:))]
        fn edge_sens_up(&self, _sender: &AnyObject) { crate::macos::safety::guard("edgeSensUp", || app::nudge_edge_sensitivity(0.25)); }
        #[unsafe(method(cycleTopLeft:))]
        fn cycle_top_left(&self, _sender: &AnyObject) { crate::macos::safety::guard("cycleTopLeft", || app::cycle_corner(EdgeRegion::TopLeft)); }
        #[unsafe(method(cycleTopRight:))]
        fn cycle_top_right(&self, _sender: &AnyObject) { crate::macos::safety::guard("cycleTopRight", || app::cycle_corner(EdgeRegion::TopRight)); }
        #[unsafe(method(cycleBottomLeft:))]
        fn cycle_bottom_left(&self, _sender: &AnyObject) { crate::macos::safety::guard("cycleBottomLeft", || app::cycle_corner(EdgeRegion::BottomLeft)); }
        #[unsafe(method(cycleBottomRight:))]
        fn cycle_bottom_right(&self, _sender: &AnyObject) { crate::macos::safety::guard("cycleBottomRight", || app::cycle_corner(EdgeRegion::BottomRight)); }
        #[unsafe(method(cycleLeftEdge:))]
        fn cycle_left_edge(&self, _sender: &AnyObject) { crate::macos::safety::guard("cycleLeftEdge", || app::cycle_edge_binding(EdgeRegion::Left)); }
        #[unsafe(method(cycleRightEdge:))]
        fn cycle_right_edge(&self, _sender: &AnyObject) { crate::macos::safety::guard("cycleRightEdge", || app::cycle_edge_binding(EdgeRegion::Right)); }
        #[unsafe(method(cycleTopEdge:))]
        fn cycle_top_edge(&self, _sender: &AnyObject) { crate::macos::safety::guard("cycleTopEdge", || app::cycle_edge_binding(EdgeRegion::Top)); }
        #[unsafe(method(cycleBottomEdge:))]
        fn cycle_bottom_edge(&self, _sender: &AnyObject) { crate::macos::safety::guard("cycleBottomEdge", || app::cycle_edge_binding(EdgeRegion::Bottom)); }
        #[unsafe(method(toggleUpdates:))]
        fn toggle_updates(&self, _sender: &AnyObject) { crate::macos::safety::guard("toggleUpdates", app::toggle_update_checks); }
        #[unsafe(method(checkUpdates:))]
        fn check_updates(&self, _sender: &AnyObject) { crate::macos::safety::guard("checkUpdates", app::check_for_updates); }

        #[unsafe(method(saveCustom:))]
        fn save_custom(&self, _sender: &AnyObject) { crate::macos::safety::guard("saveCustom", app::save_custom_preset); }
        #[unsafe(method(restoreShapes:))]
        fn restore_shapes(&self, _sender: &AnyObject) { crate::macos::safety::guard("restoreShapes", app::restore_shapes); }

        #[unsafe(method(triggerRightOption:))]
        fn trigger_right_option(&self, _sender: &AnyObject) { crate::macos::safety::guard("triggerRightOption", || app::set_trigger(ModifierKey::RightOption)); }
        #[unsafe(method(triggerFn:))]
        fn trigger_fn(&self, _sender: &AnyObject) { crate::macos::safety::guard("triggerFn", || app::set_trigger(ModifierKey::Fn)); }
        #[unsafe(method(modeHold:))]
        fn mode_hold(&self, _sender: &AnyObject) { crate::macos::safety::guard("modeHold", || app::set_trigger_mode(TriggerMode::Hold)); }
        #[unsafe(method(modeToggle:))]
        fn mode_toggle(&self, _sender: &AnyObject) { crate::macos::safety::guard("modeToggle", || app::set_trigger_mode(TriggerMode::Toggle)); }
        #[unsafe(method(toggleFreeze:))]
        fn toggle_freeze(&self, _sender: &AnyObject) { crate::macos::safety::guard("toggleFreeze", app::toggle_freeze); }
        #[unsafe(method(toggleHaptics:))]
        fn toggle_haptics(&self, _sender: &AnyObject) { crate::macos::safety::guard("toggleHaptics", app::toggle_haptics); }
        #[unsafe(method(hudFull:))]
        fn hud_full(&self, _sender: &AnyObject) { crate::macos::safety::guard("hudFull", || app::set_hud(HUDMode::FullPad)); }
        #[unsafe(method(hudMinimal:))]
        fn hud_minimal(&self, _sender: &AnyObject) { crate::macos::safety::guard("hudMinimal", || app::set_hud(HUDMode::Minimal)); }
        #[unsafe(method(hudOff:))]
        fn hud_off(&self, _sender: &AnyObject) { crate::macos::safety::guard("hudOff", || app::set_hud(HUDMode::Off)); }
        #[unsafe(method(toggleLogin:))]
        fn toggle_login(&self, _sender: &AnyObject) { crate::macos::safety::guard("toggleLogin", app::toggle_login); }
        #[unsafe(method(toggleMenuBar:))]
        fn toggle_menu_bar(&self, _sender: &AnyObject) { crate::macos::safety::guard("toggleMenuBar", app::toggle_menu_bar); }

        #[unsafe(method(exportConfig:))]
        fn export_config(&self, _sender: &AnyObject) { crate::macos::safety::guard("exportConfig", app::export_config); }
        #[unsafe(method(importConfig:))]
        fn import_config(&self, _sender: &AnyObject) { crate::macos::safety::guard("importConfig", app::import_config); }
        #[unsafe(method(resetDefaults:))]
        fn reset_defaults(&self, _sender: &AnyObject) { crate::macos::safety::guard("resetDefaults", app::reset_defaults); }
        #[unsafe(method(clearLog:))]
        fn clear_log(&self, _sender: &AnyObject) { crate::macos::safety::guard("clearLog", app::clear_log); }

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

#[cfg(test)]
mod tests {
    use openpad_core::{
        accessibility_notification_should_refresh_window, should_refresh_visible_window,
        StoredWindowPhase, RETAINED_WINDOW_RELEASED_WHEN_CLOSED,
    };

    #[test]
    fn settings_window_refresh_requires_a_live_visible_handle() {
        assert!(!should_refresh_visible_window(false, false));
        assert!(!should_refresh_visible_window(true, false));
        assert!(should_refresh_visible_window(true, true));
    }

    #[test]
    fn accessibility_notification_after_close_does_not_rebuild() {
        let phase = StoredWindowPhase::Visible.after_close(RETAINED_WINDOW_RELEASED_WHEN_CLOSED);
        assert!(phase.can_message());
        assert!(!accessibility_notification_should_refresh_window(
            true,
            phase.should_refresh()
        ));
    }
}

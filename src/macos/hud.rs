use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send, AnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSPanel, NSScreen, NSView, NSWindowCollectionBehavior,
    NSWindowStyleMask,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use openpad_core::{
    ButtonRow, HUDMode, HUDPosition, HUDState, PadZone, RETAINED_WINDOW_RELEASED_WHEN_CLOSED,
};
use std::cell::RefCell;

thread_local! {
    static HUD: RefCell<Option<HudController>> = const { RefCell::new(None) };
}

struct HudController {
    panel: Retained<NSPanel>,
    view: Retained<NSView>,
}

pub fn update(state: &HUDState, position: HUDPosition, opacity: f64, scale: f64) {
    if !state.is_visible || state.mode == HUDMode::Off {
        hide();
        return;
    }
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    HUD.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.is_none() {
            *slot = Some(HudController::create(mtm));
        }
        if let Some(hud) = slot.as_ref() {
            hud.show(state, position, opacity, scale, mtm);
        }
    });
}

pub fn hide() {
    HUD.with(|cell| {
        if let Some(hud) = cell.borrow().as_ref() {
            hud.panel.orderOut(None);
        }
    });
}

impl HudController {
    fn create(mtm: MainThreadMarker) -> Self {
        let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(280.0, 160.0));
        let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm),
            rect,
            NSWindowStyleMask::NonactivatingPanel | NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            false,
        );
        panel.setFloatingPanel(true);
        panel.setLevel(25); // NSStatusWindowLevel
        panel.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
        panel.setOpaque(false);
        panel.setBackgroundColor(Some(&NSColor::clearColor()));
        panel.setHasShadow(true);
        panel.setIgnoresMouseEvents(true);
        panel.setHidesOnDeactivate(false);
        // Keep the retained HUD panel alive if AppKit ever delivers close.
        unsafe {
            panel.setReleasedWhenClosed(RETAINED_WINDOW_RELEASED_WHEN_CLOSED);
        }
        let view = NSView::initWithFrame(NSView::alloc(mtm), rect);
        panel.setContentView(Some(&view));
        Self { panel, view }
    }

    fn show(
        &self,
        state: &HUDState,
        position: HUDPosition,
        opacity: f64,
        scale: f64,
        mtm: MainThreadMarker,
    ) {
        let clamped = scale.clamp(0.7, 1.6);
        let base = if state.mode == HUDMode::FullPad {
            NSSize::new(380.0, 268.0)
        } else {
            NSSize::new(300.0, 196.0)
        };
        let size = NSSize::new(base.width * clamped, base.height * clamped);
        self.panel.setContentSize(size);
        self.panel.setAlphaValue(opacity.clamp(0.2, 1.0));
        match position {
            HUDPosition::BottomCenter => {
                if let Some(screen) = NSScreen::mainScreen(mtm) {
                    let frame = screen.visibleFrame();
                    self.panel.setFrameOrigin(NSPoint::new(
                        frame.origin.x + frame.size.width / 2.0 - size.width / 2.0,
                        frame.origin.y + 36.0,
                    ));
                }
            }
            HUDPosition::NearCursor => {
                let mouse = objc2_app_kit::NSEvent::mouseLocation();
                self.panel
                    .setFrameOrigin(NSPoint::new(mouse.x + 18.0, mouse.y - size.height - 18.0));
            }
        }
        draw_hud(&self.view, state);
        self.panel.orderFrontRegardless();
    }
}

fn draw_hud(view: &NSView, state: &HUDState) {
    unsafe {
        view.setNeedsDisplay(true);
        let bounds = view.bounds();
        let image: Retained<objc2_app_kit::NSImage> = msg_send![
            objc2_app_kit::NSImage::alloc(),
            initWithSize: bounds.size
        ];
        let _: () = msg_send![&image, lockFocus];
        let bg = NSColor::colorWithCalibratedWhite_alpha(0.08, 0.92);
        bg.setFill();
        let path: Retained<AnyObject> = msg_send![class!(NSBezierPath), bezierPathWithRoundedRect: bounds, xRadius: 16.0, yRadius: 16.0];
        let _: () = msg_send![&path, fill];

        let title = if let Some(button) = &state.hovered_button {
            button.clone()
        } else if !state.title.is_empty() {
            state.title.clone()
        } else {
            "OpenPad".into()
        };
        let subtitle = state
            .hovered_action
            .clone()
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| state.subtitle.clone());
        draw_text(&title, 16.0, bounds.size.height - 28.0, 13.0, true);
        draw_text(&subtitle, 16.0, bounds.size.height - 46.0, 11.0, false);

        let pad = NSRect::new(
            NSPoint::new(16.0, 16.0),
            NSSize::new(bounds.size.width - 32.0, bounds.size.height - 70.0),
        );
        NSColor::colorWithCalibratedWhite_alpha(0.0, 0.28).setFill();
        let pad_path: Retained<AnyObject> = msg_send![class!(NSBezierPath), bezierPathWithRoundedRect: pad, xRadius: 12.0, yRadius: 12.0];
        let _: () = msg_send![&pad_path, fill];

        if let Some(layout) = &state.layout {
            fill_zone(
                pad,
                0.0,
                0.0,
                layout.metrics.edge_width,
                1.0,
                state.active_zone == PadZone::LeftEdge,
            );
            fill_zone(
                pad,
                1.0 - layout.metrics.edge_width,
                0.0,
                layout.metrics.edge_width,
                1.0,
                state.active_zone == PadZone::RightEdge,
            );
            fill_zone(
                pad,
                0.0,
                1.0 - layout.metrics.top_height,
                1.0,
                layout.metrics.top_height,
                state.active_zone == PadZone::TopButtons,
            );
            if layout.zones.bottom_edge {
                fill_zone(
                    pad,
                    0.0,
                    0.0,
                    1.0,
                    layout.metrics.bottom_height,
                    state.active_zone == PadZone::BottomEdge,
                );
            }
            if layout.buttons.len() == 1 {
                let slots = ButtonRow::visual_slots(&layout.buttons);
                if let Some((start, width)) = slots.first() {
                    let label_x = pad.origin.x + (*start + *width / 2.0) * pad.size.width - 28.0;
                    let label_y = pad.origin.y
                        + (1.0 - layout.metrics.top_height / 2.0) * pad.size.height
                        - 6.0;
                    draw_text(&layout.buttons[0].label, label_x, label_y, 10.0, true);
                }
            }
        }

        if state.stroke.len() > 1 {
            let stroke: Retained<AnyObject> = msg_send![class!(NSBezierPath), bezierPath];
            let first = state.stroke[0];
            let _: () = msg_send![&stroke, moveToPoint: NSPoint::new(pad.origin.x + first.x * pad.size.width, pad.origin.y + first.y * pad.size.height)];
            for point in state.stroke.iter().skip(1) {
                let _: () = msg_send![&stroke, lineToPoint: NSPoint::new(pad.origin.x + point.x * pad.size.width, pad.origin.y + point.y * pad.size.height)];
            }
            NSColor::systemBlueColor().setStroke();
            let _: () = msg_send![&stroke, setLineWidth: 2.0];
            let _: () = msg_send![&stroke, stroke];
        }

        if let Some(finger) = state.finger {
            let cx = pad.origin.x + finger.x * pad.size.width;
            let cy = pad.origin.y + finger.y * pad.size.height;
            let dot = NSRect::new(NSPoint::new(cx - 6.0, cy - 6.0), NSSize::new(12.0, 12.0));
            NSColor::whiteColor().setFill();
            let oval: Retained<AnyObject> =
                msg_send![class!(NSBezierPath), bezierPathWithOvalInRect: dot];
            let _: () = msg_send![&oval, fill];
        }

        if let Some(level) = state.slider_level {
            let bar = NSRect::new(
                NSPoint::new(16.0, 8.0),
                NSSize::new((bounds.size.width - 32.0) * level.clamp(0.0, 1.0), 4.0),
            );
            NSColor::systemBlueColor().setFill();
            let bar_path: Retained<AnyObject> =
                msg_send![class!(NSBezierPath), bezierPathWithRect: bar];
            let _: () = msg_send![&bar_path, fill];
        }

        if state.confirmation_flash {
            NSColor::systemBlueColor()
                .colorWithAlphaComponent(0.25)
                .setFill();
            let _: () = msg_send![&path, fill];
        }

        let _: () = msg_send![&image, unlockFocus];
        let image_view: Retained<objc2_app_kit::NSImageView> = msg_send![
            objc2_app_kit::NSImageView::alloc(view.mtm()),
            initWithFrame: bounds
        ];
        let _: () = msg_send![&image_view, setImage: &*image];
        let image_view_as_view: &NSView = &image_view;
        view.addSubview(image_view_as_view);
    }
}

fn fill_zone(pad: NSRect, x: f64, y: f64, w: f64, h: f64, active: bool) {
    let rect = NSRect::new(
        NSPoint::new(
            pad.origin.x + x * pad.size.width,
            pad.origin.y + y * pad.size.height,
        ),
        NSSize::new(w * pad.size.width, h * pad.size.height),
    );
    unsafe {
        if active {
            NSColor::systemBlueColor()
                .colorWithAlphaComponent(0.32)
                .setFill();
        } else {
            NSColor::colorWithCalibratedWhite_alpha(1.0, 0.06).setFill();
        }
        let path: Retained<AnyObject> = msg_send![class!(NSBezierPath), bezierPathWithRect: rect];
        let _: () = msg_send![&path, fill];
    }
}

fn draw_text(text: &str, x: f64, y: f64, size: f64, bold: bool) {
    unsafe {
        let string = NSString::from_str(text);
        let font: Retained<AnyObject> = if bold {
            msg_send![class!(NSFont), boldSystemFontOfSize: size]
        } else {
            msg_send![class!(NSFont), systemFontOfSize: size]
        };
        let color = NSColor::whiteColor();
        let objects = objc2_foundation::NSArray::from_slice(&[&*font, &*color]);
        let keys = objc2_foundation::NSArray::from_slice(&[
            &*NSString::from_str("NSFont"),
            &*NSString::from_str("NSColor"),
        ]);
        let dict: Retained<AnyObject> =
            msg_send![class!(NSDictionary), dictionaryWithObjects: &*objects, forKeys: &*keys];
        let _: () = msg_send![&string, drawAtPoint: NSPoint::new(x, y), withAttributes: &*dict];
    }
}

use crate::macos::window;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
#[allow(unused_imports)]
use objc2::DefinedClass;
use objc2::{class, define_class, msg_send, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSColor, NSEvent, NSView};
use objc2_foundation::{NSObjectProtocol, NSPoint, NSRect, NSSize, NSString};
use openpad_core::{
    diagram_region_label, landscape_trackpad_frame, EdgeGestureSettings, EdgeRegion, PadRect,
    TrackpadDiagram,
};
use std::cell::{Cell, RefCell};

pub struct TrackpadIvars {
    selected: Cell<EdgeRegion>,
    settings: RefCell<EdgeGestureSettings>,
    enabled: Cell<bool>,
    corners: RefCell<[String; 4]>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[ivars = TrackpadIvars]
    pub struct TrackpadDiagramView;

    unsafe impl NSObjectProtocol for TrackpadDiagramView {}

    impl TrackpadDiagramView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            false
        }

        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty: NSRect) {
            crate::macos::safety::guard("drawTrackpad", || self.paint());
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            crate::macos::safety::guard("clickTrackpad", || {
                let loc = event.locationInWindow();
                let point = self.convertPoint_fromView(loc, None);
                let diagram = self.diagram();
                let region = diagram.region_at_view_point(point.x, point.y);
                if region != EdgeRegion::None {
                    self.ivars().selected.set(region);
                    self.setNeedsDisplay(true);
                    window::select_region(region);
                }
            });
        }
    }
);

impl TrackpadDiagramView {
    pub fn create(
        mtm: MainThreadMarker,
        frame: NSRect,
        settings: EdgeGestureSettings,
        selected: EdgeRegion,
        enabled: bool,
        corners: [String; 4],
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(TrackpadIvars {
            selected: Cell::new(selected),
            settings: RefCell::new(settings.clamped()),
            enabled: Cell::new(enabled),
            corners: RefCell::new(corners),
        });
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }

    fn diagram(&self) -> TrackpadDiagram {
        let bounds = self.bounds();
        let gutter_x = 10.0;
        let gutter_y = 10.0;
        let available_w = (bounds.size.width - gutter_x * 2.0).max(180.0);
        let available_h = (bounds.size.height - gutter_y * 2.0).max(120.0);
        let fitted = landscape_trackpad_frame(available_w, available_h);
        let pad = PadRect::new(
            (bounds.size.width - fitted.width) / 2.0,
            (bounds.size.height - fitted.height) / 2.0,
            fitted.width,
            fitted.height,
        );
        TrackpadDiagram::new(pad, self.ivars().settings.borrow().clone())
    }

    fn paint(&self) {
        let bounds = self.bounds();
        let diagram = self.diagram();
        let selected = self.ivars().selected.get();
        let enabled = self.ivars().enabled.get();
        let settings = self.ivars().settings.borrow().clone();
        unsafe {
            NSColor::clearColor().setFill();
            let bg = NSRect::new(NSPoint::new(0.0, 0.0), bounds.size);
            let _: () = msg_send![class!(NSBezierPath), fillRect: bg];

            let silhouette = ns_rect(diagram.pad);
            let body = NSColor::controlBackgroundColor().colorWithAlphaComponent(0.72);
            body.setFill();
            let path: Retained<AnyObject> = msg_send![
                class!(NSBezierPath),
                bezierPathWithRoundedRect: silhouette,
                xRadius: 22.0,
                yRadius: 22.0
            ];
            let _: () = msg_send![&path, fill];

            NSColor::separatorColor().setStroke();
            let _: () = msg_send![&path, setLineWidth: 1.0];
            let _: () = msg_send![&path, stroke];

            let accent = if enabled {
                NSColor::controlAccentColor()
            } else {
                NSColor::tertiaryLabelColor()
            };

            for region in [
                EdgeRegion::Left,
                EdgeRegion::Right,
                EdgeRegion::Top,
                EdgeRegion::Bottom,
            ] {
                fill_region(&diagram, region, region == selected, &accent, 0.18, 0.42);
            }
            for region in [
                EdgeRegion::TopLeft,
                EdgeRegion::TopRight,
                EdgeRegion::BottomLeft,
                EdgeRegion::BottomRight,
            ] {
                fill_region(&diagram, region, region == selected, &accent, 0.28, 0.55);
            }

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
                draw_region_label(
                    &diagram_region_label(region, &settings),
                    label_rect(&diagram, region),
                    region,
                );
            }

            let hint = if enabled {
                "Click an edge or corner"
            } else {
                "Gestures off"
            };
            draw_centered(hint, silhouette, 11.0);
        }
        let _ = self.ivars().corners.borrow();
    }
}

fn ns_rect(rect: PadRect) -> NSRect {
    NSRect::new(
        NSPoint::new(rect.x, rect.y),
        NSSize::new(rect.width, rect.height),
    )
}

fn label_rect(diagram: &TrackpadDiagram, region: EdgeRegion) -> NSRect {
    let pad = diagram.pad;
    let region_rect = diagram.region_rect(region);
    let mut rect = match region {
        EdgeRegion::Left => NSRect::new(
            NSPoint::new(region_rect.x + region_rect.width + 4.0, region_rect.y),
            NSSize::new(78.0, region_rect.height),
        ),
        EdgeRegion::Right => NSRect::new(
            NSPoint::new(region_rect.x - 82.0, region_rect.y),
            NSSize::new(78.0, region_rect.height),
        ),
        EdgeRegion::TopLeft | EdgeRegion::BottomLeft => NSRect::new(
            NSPoint::new(region_rect.x + 4.0, region_rect.y),
            NSSize::new(region_rect.width + 36.0, region_rect.height),
        ),
        EdgeRegion::TopRight | EdgeRegion::BottomRight => NSRect::new(
            NSPoint::new(region_rect.x - 36.0, region_rect.y),
            NSSize::new(region_rect.width + 32.0, region_rect.height),
        ),
        _ => ns_rect(region_rect),
    };
    if rect.origin.x < pad.x + 2.0 {
        rect.origin.x = pad.x + 2.0;
    }
    if rect.origin.x + rect.size.width > pad.x + pad.width - 2.0 {
        rect.origin.x = pad.x + pad.width - 2.0 - rect.size.width;
    }
    rect
}

fn fill_region(
    diagram: &TrackpadDiagram,
    region: EdgeRegion,
    selected: bool,
    accent: &NSColor,
    idle_alpha: f64,
    selected_alpha: f64,
) {
    let rect = ns_rect(diagram.region_rect(region));
    if rect.size.width <= 0.0 || rect.size.height <= 0.0 {
        return;
    }
    unsafe {
        accent
            .colorWithAlphaComponent(if selected { selected_alpha } else { idle_alpha })
            .setFill();
        let radius = if region.is_corner() { 8.0 } else { 6.0 };
        let path: Retained<AnyObject> = msg_send![
            class!(NSBezierPath),
            bezierPathWithRoundedRect: rect,
            xRadius: radius,
            yRadius: radius
        ];
        let _: () = msg_send![&path, fill];
        if selected {
            accent.setStroke();
            let _: () = msg_send![&path, setLineWidth: 1.5];
            let _: () = msg_send![&path, stroke];
        }
    }
}

fn draw_region_label(text: &str, region: NSRect, kind: EdgeRegion) {
    if region.size.width < 18.0 || region.size.height < 12.0 {
        return;
    }
    let size = if kind.is_corner() { 9.0 } else { 10.0 };
    let lines = wrap_label(text, region.size.width - 8.0, size);
    let line_h = size + 2.0;
    let total_h = line_h * lines.len() as f64;
    let mut y = region.origin.y
        + (region.size.height - total_h) / 2.0
        + (lines.len() as f64 - 1.0) * line_h;
    for line in lines {
        let width = line.chars().count() as f64 * size * 0.52;
        let x = region.origin.x + ((region.size.width - width) / 2.0).max(2.0);
        draw_text(&line, x, y, size, kind.is_corner());
        y -= line_h;
    }
}

fn wrap_label(text: &str, max_width: f64, size: f64) -> Vec<String> {
    let char_w = size * 0.52;
    let max_chars = ((max_width / char_w).floor() as usize).max(4);
    if text.chars().count() <= max_chars {
        return vec![text.to_string()];
    }
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let next = if current.is_empty() {
            word.to_string()
        } else {
            format!("{current} {word}")
        };
        if next.chars().count() <= max_chars {
            current = next;
        } else {
            if !current.is_empty() {
                lines.push(current);
            }
            current = word.to_string();
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        vec![text.to_string()]
    } else {
        lines
    }
}

fn draw_centered(text: &str, rect: NSRect, size: f64) {
    let width = text.chars().count() as f64 * size * 0.52;
    let x = rect.origin.x + (rect.size.width - width) / 2.0;
    let y = rect.origin.y + (rect.size.height - size) / 2.0;
    draw_text(text, x, y, size, true);
}

fn draw_text(text: &str, x: f64, y: f64, size: f64, bold: bool) {
    unsafe {
        let string = NSString::from_str(text);
        let font: Retained<AnyObject> = if bold {
            msg_send![class!(NSFont), boldSystemFontOfSize: size]
        } else {
            msg_send![class!(NSFont), systemFontOfSize: size]
        };
        let color = NSColor::labelColor();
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

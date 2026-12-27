use objc2::rc::Retained;
use objc2::runtime::AnyObject;
#[allow(unused_imports)]
use objc2::DefinedClass;
use objc2::{class, define_class, msg_send, sel, AnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSBackingStoreType, NSBezierPath, NSColor, NSCompositingOperation, NSEvent, NSImage, NSPanel,
    NSScreen, NSStatusWindowLevel, NSView, NSVisualEffectBlendingMode, NSVisualEffectMaterial,
    NSVisualEffectState, NSVisualEffectView, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{
    NSNumber, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, NSTimer,
};
use openpad_core::{
    right_edge_level_hud_frame, vertical_fill_height, LevelHudHideTimer, LevelHudPresentation,
    PadRect, LEVEL_HUD_FADE_SECS, LEVEL_HUD_HEIGHT, LEVEL_HUD_HIDE_DELAY_SECS, LEVEL_HUD_WIDTH,
    RETAINED_WINDOW_RELEASED_WHEN_CLOSED,
};
use std::cell::RefCell;

thread_local! {
    static LEVEL_HUD: RefCell<Option<LevelHudController>> = const { RefCell::new(None) };
    static HIDE_TIMER: RefCell<LevelHudHideTimer> = RefCell::new(LevelHudHideTimer::hidden_at_launch());
    static HANDLER: RefCell<Option<Retained<LevelHudHandler>>> = const { RefCell::new(None) };
}

struct LevelHudController {
    panel: Retained<NSPanel>,
    effect: Retained<NSVisualEffectView>,
    overlay: Retained<NSView>,
}

struct HandlerIvars;

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = HandlerIvars]
    struct LevelHudHandler;

    unsafe impl NSObjectProtocol for LevelHudHandler {}

    impl LevelHudHandler {
        #[unsafe(method(hideLevelHud:))]
        fn hide_level_hud(&self, timer: &AnyObject) {
            crate::macos::safety::guard("hideLevelHud", || {
                let generation = timer_generation(timer);
                hide_if_generation(generation);
            });
        }

        #[unsafe(method(finishLevelHudFade:))]
        fn finish_level_hud_fade(&self, timer: &AnyObject) {
            crate::macos::safety::guard("finishLevelHudFade", || {
                let generation = timer_generation(timer);
                order_out_if_generation(generation);
            });
        }
    }
);

impl LevelHudHandler {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(HandlerIvars);
        unsafe { msg_send![super(this), init] }
    }
}

fn handler(mtm: MainThreadMarker) -> Option<Retained<LevelHudHandler>> {
    HANDLER.with(|cell| {
        let mut slot = cell.try_borrow_mut().ok()?;
        if slot.is_none() {
            *slot = Some(LevelHudHandler::new(mtm));
        }
        slot.as_ref().cloned()
    })
}

fn timer_generation(timer: &AnyObject) -> u64 {
    unsafe {
        let info: Option<Retained<AnyObject>> = msg_send![timer, userInfo];
        let Some(info) = info else {
            return 0;
        };
        let number: &NSNumber = &*(Retained::as_ptr(&info) as *const NSNumber);
        number.as_u64()
    }
}

/// Show or refresh the right-edge pill. Creates the panel lazily so launch
/// never orders a HUD on screen.
pub fn show(presentation: LevelHudPresentation) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let generation = HIDE_TIMER.with(|cell| cell.borrow_mut().note_adjustment());
    LEVEL_HUD.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.is_none() {
            *slot = Some(LevelHudController::create(mtm));
        }
        if let Some(hud) = slot.as_ref() {
            hud.show(presentation, mtm);
        }
    });
    schedule_hide(mtm, generation);
}

pub fn hide_now() {
    HIDE_TIMER.with(|cell| cell.borrow_mut().hide_now());
    LEVEL_HUD.with(|cell| {
        if let Some(hud) = cell.borrow().as_ref() {
            hud.panel.setAlphaValue(0.0);
            hud.panel.orderOut(None);
        }
    });
}

fn hide_if_generation(generation: u64) {
    let should_hide = HIDE_TIMER.with(|cell| cell.borrow_mut().hide_if_current(generation));
    if !should_hide {
        return;
    }
    LEVEL_HUD.with(|cell| {
        if let Some(hud) = cell.borrow().as_ref() {
            fade_out(&hud.panel);
        }
    });
    if let Some(mtm) = MainThreadMarker::new() {
        schedule_timer(
            mtm,
            LEVEL_HUD_FADE_SECS,
            sel!(finishLevelHudFade:),
            generation,
        );
    }
}

fn order_out_if_generation(generation: u64) {
    let should_order_out = HIDE_TIMER.with(|cell| {
        let timer = cell.borrow();
        !timer.is_visible() && timer.generation() == generation
    });
    if !should_order_out {
        return;
    }
    LEVEL_HUD.with(|cell| {
        if let Some(hud) = cell.borrow().as_ref() {
            hud.panel.orderOut(None);
        }
    });
}

fn schedule_hide(mtm: MainThreadMarker, generation: u64) {
    schedule_timer(
        mtm,
        LEVEL_HUD_HIDE_DELAY_SECS,
        sel!(hideLevelHud:),
        generation,
    );
}

fn schedule_timer(
    mtm: MainThreadMarker,
    delay: f64,
    selector: objc2::runtime::Sel,
    generation: u64,
) {
    let Some(handler) = handler(mtm) else {
        return;
    };
    let info = NSNumber::new_u64(generation);
    let info_obj: &AnyObject = unsafe { &*(Retained::as_ptr(&info) as *const AnyObject) };
    let target: &AnyObject = unsafe { &*(Retained::as_ptr(&handler) as *const AnyObject) };
    unsafe {
        let _: Retained<NSTimer> =
            NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                delay,
                target,
                selector,
                Some(info_obj),
                false,
            );
    }
}

fn fade_out(panel: &NSPanel) {
    unsafe {
        let _: () = msg_send![class!(NSAnimationContext), beginGrouping];
        let context: Option<Retained<AnyObject>> =
            msg_send![class!(NSAnimationContext), currentContext];
        if let Some(context) = context {
            let _: () = msg_send![&context, setDuration: LEVEL_HUD_FADE_SECS];
        }
        let animator: Retained<AnyObject> = msg_send![panel, animator];
        let _: () = msg_send![&animator, setAlphaValue: 0.0f64];
        let _: () = msg_send![class!(NSAnimationContext), endGrouping];
    }
}

impl LevelHudController {
    fn create(mtm: MainThreadMarker) -> Self {
        let rect = NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(LEVEL_HUD_WIDTH, LEVEL_HUD_HEIGHT),
        );
        let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm),
            rect,
            NSWindowStyleMask::NonactivatingPanel | NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            false,
        );
        panel.setFloatingPanel(true);
        panel.setLevel(NSStatusWindowLevel);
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
        panel.setAlphaValue(0.0);
        unsafe {
            panel.setReleasedWhenClosed(RETAINED_WINDOW_RELEASED_WHEN_CLOSED);
        }

        let effect = NSVisualEffectView::initWithFrame(NSVisualEffectView::alloc(mtm), rect);
        effect.setMaterial(NSVisualEffectMaterial::HUDWindow);
        effect.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
        effect.setState(NSVisualEffectState::Active);
        style_capsule(&effect, LEVEL_HUD_WIDTH / 2.0);
        let effect_view: &NSView = &effect;
        panel.setContentView(Some(effect_view));

        let overlay = NSView::initWithFrame(NSView::alloc(mtm), rect);
        overlay.setWantsLayer(true);
        effect.addSubview(&overlay);

        // Stay ordered out until the first real volume/brightness adjustment.
        panel.orderOut(None);

        Self {
            panel,
            effect,
            overlay,
        }
    }

    fn show(&self, presentation: LevelHudPresentation, mtm: MainThreadMarker) {
        let frame = active_screen_frame(mtm);
        self.panel.setFrame_display(
            NSRect::new(
                NSPoint::new(frame.x, frame.y),
                NSSize::new(frame.width, frame.height),
            ),
            true,
        );
        self.effect.setFrame(NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(frame.width, frame.height),
        ));
        self.overlay.setFrame(NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(frame.width, frame.height),
        ));
        style_capsule(&self.effect, frame.width / 2.0);
        draw_level(&self.overlay, presentation);
        self.panel.setAlphaValue(1.0);
        self.panel.orderFrontRegardless();
    }
}

fn active_screen_frame(mtm: MainThreadMarker) -> PadRect {
    let mouse = NSEvent::mouseLocation();
    let screens = NSScreen::screens(mtm);
    for screen in screens.iter() {
        let frame = screen.frame();
        if mouse.x >= frame.origin.x
            && mouse.x < frame.origin.x + frame.size.width
            && mouse.y >= frame.origin.y
            && mouse.y < frame.origin.y + frame.size.height
        {
            return visible_pad_rect(screen.visibleFrame());
        }
    }
    NSScreen::mainScreen(mtm)
        .map(|screen| visible_pad_rect(screen.visibleFrame()))
        .unwrap_or_else(|| right_edge_level_hud_frame(PadRect::new(0.0, 0.0, 1440.0, 900.0)))
}

fn visible_pad_rect(frame: NSRect) -> PadRect {
    right_edge_level_hud_frame(PadRect::new(
        frame.origin.x,
        frame.origin.y,
        frame.size.width,
        frame.size.height,
    ))
}

fn style_capsule(view: &NSVisualEffectView, radius: f64) {
    let view: &NSView = view;
    view.setWantsLayer(true);
    unsafe {
        let layer: Option<Retained<AnyObject>> = msg_send![view, layer];
        let Some(layer) = layer else {
            return;
        };
        let _: () = msg_send![&layer, setCornerRadius: radius];
        let _: () = msg_send![&layer, setMasksToBounds: true];
        let _: () = msg_send![&layer, setBorderWidth: 1.0f64];
        let border = NSColor::colorWithCalibratedWhite_alpha(1.0, 0.22);
        let _: () = msg_send![&layer, setBorderColor: &*border.CGColor()];
    }
}

fn draw_level(view: &NSView, presentation: LevelHudPresentation) {
    view.setSubviews(&objc2_foundation::NSArray::new());
    let bounds = view.bounds();
    unsafe {
        view.setNeedsDisplay(true);
        let image: Retained<NSImage> = msg_send![NSImage::alloc(), initWithSize: bounds.size];
        let _: () = msg_send![&image, lockFocus];

        let track = NSRect::new(
            NSPoint::new((bounds.size.width - 8.0) / 2.0, 36.0),
            NSSize::new(8.0, (bounds.size.height - 52.0).max(24.0)),
        );
        NSColor::colorWithCalibratedWhite_alpha(1.0, 0.16).setFill();
        let track_path = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(track, 4.0, 4.0);
        track_path.fill();

        let fill_h =
            vertical_fill_height(presentation.level, track.size.height, presentation.muted);
        if fill_h > 0.5 {
            let fill = NSRect::new(track.origin, NSSize::new(track.size.width, fill_h));
            NSColor::whiteColor().setFill();
            let fill_path = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(fill, 4.0, 4.0);
            fill_path.fill();
        }

        let icon_rect = NSRect::new(
            NSPoint::new((bounds.size.width - 16.0) / 2.0, 12.0),
            NSSize::new(16.0, 16.0),
        );
        if let Some(symbol) = NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str(presentation.symbol_name()),
            Some(&NSString::from_str("Level")),
        ) {
            symbol.setTemplate(true);
            NSColor::whiteColor().setFill();
            symbol.drawInRect_fromRect_operation_fraction(
                icon_rect,
                NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(0.0, 0.0)),
                NSCompositingOperation::SourceOver,
                1.0,
            );
        } else {
            draw_fallback_icon(icon_rect, presentation);
        }

        let _: () = msg_send![&image, unlockFocus];
        let image_view: Retained<objc2_app_kit::NSImageView> = msg_send![
            objc2_app_kit::NSImageView::alloc(view.mtm()),
            initWithFrame: bounds
        ];
        let _: () = msg_send![&image_view, setImage: &*image];
        view.addSubview(&image_view);
    }
}

fn draw_fallback_icon(rect: NSRect, presentation: LevelHudPresentation) {
    NSColor::whiteColor().setFill();
    NSColor::whiteColor().setStroke();
    match presentation.kind {
        openpad_core::LevelHudKind::Volume => {
            let body = NSRect::new(
                NSPoint::new(rect.origin.x + 1.0, rect.origin.y + 5.0),
                NSSize::new(5.0, 6.0),
            );
            NSBezierPath::bezierPathWithRect(body).fill();
            if presentation.muted || presentation.level <= 0.001 {
                let slash = NSBezierPath::bezierPath();
                slash.moveToPoint(NSPoint::new(rect.origin.x + 2.0, rect.origin.y + 2.0));
                slash.lineToPoint(NSPoint::new(
                    rect.origin.x + rect.size.width - 2.0,
                    rect.origin.y + rect.size.height - 2.0,
                ));
                slash.setLineWidth(1.4);
                slash.stroke();
            }
        }
        openpad_core::LevelHudKind::Brightness => {
            let sun = NSRect::new(
                NSPoint::new(rect.origin.x + 4.0, rect.origin.y + 4.0),
                NSSize::new(8.0, 8.0),
            );
            NSBezierPath::bezierPathWithOvalInRect(sun).fill();
        }
    }
}

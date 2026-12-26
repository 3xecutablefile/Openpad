use crate::macos::multitouch::{EDGE_SLIDE_ACTIVE, PAD_ACTIVE};
use openpad_core::{CursorFreezeLogic, PointerDecision};
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use std::sync::{Mutex, Once};

static TAP_PORT: AtomicPtr<std::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());
static TAP_ACTIVE: AtomicBool = AtomicBool::new(false);
static SHOULD_FREEZE: AtomicBool = AtomicBool::new(false);
static ENGINE_SUPPRESS: AtomicBool = AtomicBool::new(false);
static mut ON_FLAGS: Option<fn(u64)> = None;
static mut ON_ESCAPE: Option<fn()> = None;
static mut RUNLOOP_SOURCE: *mut std::ffi::c_void = std::ptr::null_mut();
static mut FREEZE_CELL: *const Mutex<CursorFreezeLogic> = std::ptr::null();
static FREEZE_INIT: Once = Once::new();

#[repr(C)]
struct CGPoint {
    x: f64,
    y: f64,
}

type CGEventRef = *mut std::ffi::c_void;
type CGEventTapProxy = *mut std::ffi::c_void;
type CFMachPortRef = *mut std::ffi::c_void;
type CGEventTapCallBack =
    extern "C" fn(CGEventTapProxy, u32, CGEventRef, *mut std::ffi::c_void) -> CGEventRef;

const HID_TAP: u32 = 0;
const SESSION_TAP: u32 = 1;
const HEAD_INSERT: u32 = 0;
const DEFAULT_TAP: u32 = 0;

const LEFT_DOWN: u32 = 1;
const LEFT_UP: u32 = 2;
const RIGHT_DOWN: u32 = 3;
const RIGHT_UP: u32 = 4;
const MOUSE_MOVED: u32 = 5;
const LEFT_DRAG: u32 = 6;
const RIGHT_DRAG: u32 = 7;
const KEY_DOWN: u32 = 10;
const FLAGS_CHANGED: u32 = 12;
const SCROLL: u32 = 22;
const OTHER_DOWN: u32 = 25;
const OTHER_UP: u32 = 26;
const OTHER_DRAG: u32 = 27;
const TAP_DISABLED_TIMEOUT: u32 = 0xFFFFFFFE;
const TAP_DISABLED_USER: u32 = 0xFFFFFFFF;
const KEYCODE_FIELD: u32 = 9;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events: u64,
        callback: CGEventTapCallBack,
        user_info: *mut std::ffi::c_void,
    ) -> CFMachPortRef;
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    fn CGEventGetFlags(event: CGEventRef) -> u64;
    fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
    fn CGEventCreate(source: *const std::ffi::c_void) -> CGEventRef;
    fn CGEventGetLocation(event: CGEventRef) -> CGPoint;
    fn CGAssociateMouseAndMouseCursorPosition(connected: u32);
    fn CGWarpMouseCursorPosition(point: CGPoint);
    fn CFRelease(cf: *mut std::ffi::c_void);
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFRunLoopCommonModes: *const std::ffi::c_void;
    fn CFMachPortCreateRunLoopSource(
        allocator: *const std::ffi::c_void,
        port: CFMachPortRef,
        order: isize,
    ) -> *mut std::ffi::c_void;
    fn CFRunLoopGetMain() -> *mut std::ffi::c_void;
    fn CFRunLoopAddSource(
        rl: *mut std::ffi::c_void,
        source: *mut std::ffi::c_void,
        mode: *const std::ffi::c_void,
    );
    fn CFRunLoopRemoveSource(
        rl: *mut std::ffi::c_void,
        source: *mut std::ffi::c_void,
        mode: *const std::ffi::c_void,
    );
}

pub fn is_tap_active() -> bool {
    TAP_ACTIVE.load(Ordering::Relaxed)
}

pub fn set_callbacks(on_flags: fn(u64), on_escape: fn()) {
    unsafe {
        ON_FLAGS = Some(on_flags);
        ON_ESCAPE = Some(on_escape);
    }
}

pub fn set_freeze_wanted(wanted: bool) {
    SHOULD_FREEZE.store(wanted, Ordering::Relaxed);
    if wanted {
        freeze();
    } else {
        restore();
    }
}

pub fn set_engine_suppress(suppress: bool) {
    ENGINE_SUPPRESS.store(suppress, Ordering::Relaxed);
}

pub fn start() {
    ensure_tap_running();
}

pub fn ensure_tap_running() {
    if TAP_ACTIVE.load(Ordering::Relaxed) {
        return;
    }
    let mask = event_mask();
    let mut port = unsafe {
        CGEventTapCreate(
            HID_TAP,
            HEAD_INSERT,
            DEFAULT_TAP,
            mask,
            callback,
            std::ptr::null_mut(),
        )
    };
    if port.is_null() {
        port = unsafe {
            CGEventTapCreate(
                SESSION_TAP,
                HEAD_INSERT,
                DEFAULT_TAP,
                mask,
                callback,
                std::ptr::null_mut(),
            )
        };
    }
    if port.is_null() {
        TAP_ACTIVE.store(false, Ordering::Relaxed);
        return;
    }
    unsafe {
        let source = CFMachPortCreateRunLoopSource(std::ptr::null(), port, 0);
        CFRunLoopAddSource(CFRunLoopGetMain(), source, kCFRunLoopCommonModes);
        CGEventTapEnable(port, true);
        RUNLOOP_SOURCE = source;
    }
    TAP_PORT.store(port, Ordering::Relaxed);
    TAP_ACTIVE.store(true, Ordering::Relaxed);
}

pub fn stop() {
    restore();
    let port = TAP_PORT.swap(std::ptr::null_mut(), Ordering::Relaxed);
    if !port.is_null() {
        unsafe {
            CGEventTapEnable(port, false);
            if !RUNLOOP_SOURCE.is_null() {
                CFRunLoopRemoveSource(CFRunLoopGetMain(), RUNLOOP_SOURCE, kCFRunLoopCommonModes);
                RUNLOOP_SOURCE = std::ptr::null_mut();
            }
        }
    }
    TAP_ACTIVE.store(false, Ordering::Relaxed);
}

fn event_mask() -> u64 {
    (1u64 << MOUSE_MOVED)
        | (1u64 << LEFT_DOWN)
        | (1u64 << LEFT_UP)
        | (1u64 << RIGHT_DOWN)
        | (1u64 << RIGHT_UP)
        | (1u64 << OTHER_DOWN)
        | (1u64 << OTHER_UP)
        | (1u64 << LEFT_DRAG)
        | (1u64 << RIGHT_DRAG)
        | (1u64 << OTHER_DRAG)
        | (1u64 << SCROLL)
        | (1u64 << FLAGS_CHANGED)
        | (1u64 << KEY_DOWN)
}

fn freeze_state() -> std::sync::MutexGuard<'static, CursorFreezeLogic> {
    FREEZE_INIT.call_once(|| unsafe {
        FREEZE_CELL = Box::into_raw(Box::new(Mutex::new(CursorFreezeLogic::new())));
    });
    unsafe {
        (*FREEZE_CELL)
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

fn current_location() -> (f64, f64) {
    unsafe {
        let event = CGEventCreate(std::ptr::null());
        if event.is_null() {
            return (0.0, 0.0);
        }
        let point = CGEventGetLocation(event);
        CFRelease(event);
        (point.x, point.y)
    }
}

fn freeze() {
    let mut state = freeze_state();
    let anchor = state.freeze(current_location());
    unsafe {
        CGAssociateMouseAndMouseCursorPosition(0);
        CGWarpMouseCursorPosition(CGPoint {
            x: anchor.0,
            y: anchor.1,
        });
    }
}

fn pin() {
    let state = freeze_state();
    if let Some(anchor) = state.pin() {
        unsafe {
            CGAssociateMouseAndMouseCursorPosition(0);
            CGWarpMouseCursorPosition(CGPoint {
                x: anchor.0,
                y: anchor.1,
            });
        }
    }
}

pub fn restore() {
    let mut state = freeze_state();
    let saved = state.restore();
    unsafe {
        CGAssociateMouseAndMouseCursorPosition(1);
        if let Some(anchor) = saved {
            CGWarpMouseCursorPosition(CGPoint {
                x: anchor.0,
                y: anchor.1,
            });
        }
    }
}

fn is_pointer_event(kind: u32) -> bool {
    matches!(
        kind,
        MOUSE_MOVED
            | LEFT_DOWN
            | LEFT_UP
            | RIGHT_DOWN
            | RIGHT_UP
            | OTHER_DOWN
            | OTHER_UP
            | LEFT_DRAG
            | RIGHT_DRAG
            | OTHER_DRAG
            | SCROLL
    )
}

extern "C" fn callback(
    proxy: CGEventTapProxy,
    kind: u32,
    event: CGEventRef,
    info: *mut std::ffi::c_void,
) -> CGEventRef {
    let mut result = event;
    crate::macos::safety::guard("eventTap", || {
        result = callback_inner(proxy, kind, event, info);
    });
    result
}

fn callback_inner(
    _proxy: CGEventTapProxy,
    kind: u32,
    event: CGEventRef,
    _info: *mut std::ffi::c_void,
) -> CGEventRef {
    if kind == TAP_DISABLED_TIMEOUT || kind == TAP_DISABLED_USER {
        restore();
        let port = TAP_PORT.load(Ordering::Relaxed);
        if !port.is_null() {
            unsafe { CGEventTapEnable(port, true) };
        }
        if SHOULD_FREEZE.load(Ordering::Relaxed) {
            freeze();
        }
        return event;
    }
    if kind == FLAGS_CHANGED {
        unsafe {
            if let Some(handler) = ON_FLAGS {
                handler(CGEventGetFlags(event));
            }
        }
        return event;
    }
    if kind == KEY_DOWN {
        let key = unsafe { CGEventGetIntegerValueField(event, KEYCODE_FIELD) };
        if key == 53
            && (PAD_ACTIVE.load(Ordering::Relaxed) || EDGE_SLIDE_ACTIVE.load(Ordering::Relaxed))
        {
            unsafe {
                if let Some(handler) = ON_ESCAPE {
                    handler();
                }
            }
            return std::ptr::null_mut();
        }
        return event;
    }

    let pad_active = PAD_ACTIVE.load(Ordering::Relaxed);
    let edge_slide = EDGE_SLIDE_ACTIVE.load(Ordering::Relaxed);
    if !pad_active && !edge_slide {
        return event;
    }

    let decision = PointerDecision::decide(
        true,
        SHOULD_FREEZE.load(Ordering::Relaxed) || edge_slide,
        ENGINE_SUPPRESS.load(Ordering::Relaxed) || edge_slide,
    );
    if is_pointer_event(kind) {
        match decision {
            PointerDecision::SuppressAndPin => {
                pin();
                return std::ptr::null_mut();
            }
            PointerDecision::Suppress
                if matches!(
                    kind,
                    MOUSE_MOVED | LEFT_DOWN | LEFT_UP | LEFT_DRAG | RIGHT_DOWN | RIGHT_UP
                ) =>
            {
                return std::ptr::null_mut();
            }
            _ => {}
        }
    }
    event
}

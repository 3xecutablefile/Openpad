use libc::{c_void, dlopen, dlsym, RTLD_NOW};
use openpad_core::{TrackpadFrame, TrackpadTouch};
use std::ffi::CString;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

pub static PAD_ACTIVE: AtomicBool = AtomicBool::new(false);
pub static EDGE_LISTEN: AtomicBool = AtomicBool::new(false);
pub static EDGE_SLIDE_ACTIVE: AtomicBool = AtomicBool::new(false);

type DeviceRef = *mut c_void;
type ContactCallback = extern "C" fn(DeviceRef, *mut c_void, i32, f64, i32) -> i32;
type CreateListFn = extern "C" fn() -> *mut c_void;
type CreateDefaultFn = extern "C" fn() -> DeviceRef;
type RegisterFn = extern "C" fn(DeviceRef, ContactCallback);
type UnregisterFn = extern "C" fn(DeviceRef, ContactCallback);
type StartFn = extern "C" fn(DeviceRef, i32);
type StopFn = extern "C" fn(DeviceRef);

#[repr(C)]
struct MTPoint {
    x: f32,
    y: f32,
}

#[repr(C)]
struct MTVector {
    position: MTPoint,
    velocity: MTPoint,
}

#[repr(C)]
struct MTTouch {
    frame: i32,
    timestamp: f64,
    identifier: i32,
    state: i32,
    finger_id: i32,
    hand_id: i32,
    normalized: MTVector,
    size: f32,
    zero1: i32,
    angle: f32,
    major_axis: f32,
    minor_axis: f32,
    absolute: MTVector,
    zero2a: i32,
    zero2b: i32,
    density: f32,
}

struct Library {
    create_list: Option<CreateListFn>,
    create_default: Option<CreateDefaultFn>,
    register: RegisterFn,
    unregister: Option<UnregisterFn>,
    start: StartFn,
    stop: Option<StopFn>,
}

static mut LIBRARY: Option<Library> = None;
static mut DEVICES: Vec<DeviceRef> = Vec::new();
static FRAME_TX: Mutex<Option<Box<dyn Fn(TrackpadFrame) + Send>>> = Mutex::new(None);

pub fn set_handler(handler: Box<dyn Fn(TrackpadFrame) + Send>) {
    if let Ok(mut slot) = FRAME_TX.lock() {
        *slot = Some(handler);
    }
}

pub fn start() -> Result<(), &'static str> {
    unsafe {
        if (*std::ptr::addr_of!(LIBRARY)).is_some() {
            return Ok(());
        }
        let library = load().ok_or("MultitouchSupport unavailable")?;
        let mut devices = Vec::new();
        if let Some(create_list) = library.create_list {
            let list = create_list();
            if !list.is_null() {
                let count = CFArrayGetCount(list);
                for index in 0..count {
                    let value = CFArrayGetValueAtIndex(list, index);
                    if !value.is_null() {
                        devices.push(value as DeviceRef);
                    }
                }
            }
        } else if let Some(create_default) = library.create_default {
            let device = create_default();
            if !device.is_null() {
                devices.push(device);
            }
        }
        if devices.is_empty() {
            return Err("No trackpad found");
        }
        for device in &devices {
            (library.register)(*device, contact_callback);
            (library.start)(*device, 0);
        }
        *std::ptr::addr_of_mut!(DEVICES) = devices;
        *std::ptr::addr_of_mut!(LIBRARY) = Some(library);
        Ok(())
    }
}

pub fn stop() {
    unsafe {
        if let Some(library) = (*std::ptr::addr_of!(LIBRARY)).as_ref() {
            for device in (*std::ptr::addr_of!(DEVICES)).iter() {
                if let Some(unregister) = library.unregister {
                    unregister(*device, contact_callback);
                }
                if let Some(stop) = library.stop {
                    stop(*device);
                }
            }
        }
        (*std::ptr::addr_of_mut!(DEVICES)).clear();
        *std::ptr::addr_of_mut!(LIBRARY) = None;
    }
}

extern "C" fn contact_callback(
    _device: DeviceRef,
    touches: *mut c_void,
    count: i32,
    timestamp: f64,
    _frame: i32,
) -> i32 {
    // Idle hot path: ignore raw frames unless the pad or edge gestures need them.
    if !PAD_ACTIVE.load(Ordering::Relaxed) && !EDGE_LISTEN.load(Ordering::Relaxed) {
        return 0;
    }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        contact_callback_active(touches, count, timestamp);
    }));
    0
}

fn contact_callback_active(touches: *mut c_void, count: i32, timestamp: f64) {
    let mut parsed = Vec::new();
    if !touches.is_null() && count > 0 {
        unsafe {
            let buffer = std::slice::from_raw_parts(touches as *const MTTouch, count as usize);
            for touch in buffer {
                parsed.push(TrackpadTouch {
                    id: touch.identifier,
                    x: touch.normalized.position.x as f64,
                    y: touch.normalized.position.y as f64,
                    size: touch.size as f64,
                    is_touching: touch.state == 3 || touch.state == 4,
                });
            }
        }
    }
    let frame = TrackpadFrame {
        timestamp,
        touches: parsed,
    };
    if let Ok(guard) = FRAME_TX.lock() {
        if let Some(handler) = guard.as_ref() {
            handler(frame);
        }
    }
}

unsafe fn load() -> Option<Library> {
    let paths = [
        "/System/Library/PrivateFrameworks/MultitouchSupport.framework/MultitouchSupport",
        "/System/Library/PrivateFrameworks/MultitouchSupport.framework/Versions/A/MultitouchSupport",
    ];
    let mut handle = std::ptr::null_mut();
    for path in paths {
        let c = CString::new(path).ok()?;
        handle = dlopen(c.as_ptr(), RTLD_NOW);
        if !handle.is_null() {
            break;
        }
    }
    if handle.is_null() {
        return None;
    }
    let register = dlsym(
        handle,
        CString::new("MTRegisterContactFrameCallback")
            .ok()?
            .as_ptr(),
    );
    let start = dlsym(handle, CString::new("MTDeviceStart").ok()?.as_ptr());
    if register.is_null() || start.is_null() {
        return None;
    }
    Some(Library {
        create_list: transmute_opt(dlsym(
            handle,
            CString::new("MTDeviceCreateList").ok()?.as_ptr(),
        )),
        create_default: transmute_opt(dlsym(
            handle,
            CString::new("MTDeviceCreateDefault").ok()?.as_ptr(),
        )),
        register: std::mem::transmute(register),
        unregister: transmute_opt(dlsym(
            handle,
            CString::new("MTUnregisterContactFrameCallback")
                .ok()?
                .as_ptr(),
        )),
        start: std::mem::transmute(start),
        stop: transmute_opt(dlsym(handle, CString::new("MTDeviceStop").ok()?.as_ptr())),
    })
}

unsafe fn transmute_opt<T>(ptr: *mut c_void) -> Option<T> {
    if ptr.is_null() {
        None
    } else {
        Some(std::mem::transmute_copy(&ptr))
    }
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFArrayGetCount(array: *mut c_void) -> isize;
    fn CFArrayGetValueAtIndex(array: *mut c_void, index: isize) -> *const c_void;
}

use core_graphics::display::CGMainDisplayID;
use libc::{c_void, dlopen, dlsym, RTLD_NOW};
use std::ffi::CString;
use std::ptr;

const NX_KEYTYPE_BRIGHTNESS_UP: i32 = 2;
const NX_KEYTYPE_BRIGHTNESS_DOWN: i32 = 3;
const NX_KEYTYPE_PLAY: i32 = 16;
const NX_KEYTYPE_NEXT: i32 = 17;
const NX_KEYTYPE_PREVIOUS: i32 = 18;
const NX_KEYTYPE_ILLUMINATION_UP: i32 = 21;
const NX_KEYTYPE_ILLUMINATION_DOWN: i32 = 22;

#[repr(C)]
struct AudioObjectPropertyAddress {
    selector: u32,
    scope: u32,
    element: u32,
}

const K_AUDIO_OBJECT_SYSTEM_OBJECT: u32 = 1;
const K_AUDIO_HARDWARE_PROPERTY_DEFAULT_OUTPUT_DEVICE: u32 = u32::from_be_bytes(*b"dOut");
const K_AUDIO_DEVICE_PROPERTY_VOLUME_SCALAR: u32 = u32::from_be_bytes(*b"volm");
const K_AUDIO_DEVICE_PROPERTY_MUTE: u32 = u32::from_be_bytes(*b"mute");
const K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL: u32 = u32::from_be_bytes(*b"glob");
const K_AUDIO_DEVICE_PROPERTY_SCOPE_OUTPUT: u32 = u32::from_be_bytes(*b"outp");
const K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN: u32 = 0;

#[link(name = "CoreAudio", kind = "framework")]
extern "C" {
    fn AudioObjectGetPropertyData(
        object: u32,
        address: *const AudioObjectPropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        data_size: *mut u32,
        data: *mut c_void,
    ) -> i32;
    fn AudioObjectSetPropertyData(
        object: u32,
        address: *const AudioObjectPropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        data_size: u32,
        data: *const c_void,
    ) -> i32;
}

type GetBrightness = unsafe extern "C" fn(u32, *mut f32) -> i32;
type SetBrightness = unsafe extern "C" fn(u32, f32) -> i32;

fn display_services() -> (Option<GetBrightness>, Option<SetBrightness>) {
    unsafe {
        let Ok(path) = CString::new(
            "/System/Library/PrivateFrameworks/DisplayServices.framework/DisplayServices",
        ) else {
            return (None, None);
        };
        let handle = dlopen(path.as_ptr(), RTLD_NOW);
        if handle.is_null() {
            return (None, None);
        }
        let Ok(get_name) = CString::new("DisplayServicesGetBrightness") else {
            return (None, None);
        };
        let Ok(set_name) = CString::new("DisplayServicesSetBrightness") else {
            return (None, None);
        };
        let get = dlsym(handle, get_name.as_ptr());
        let set = dlsym(handle, set_name.as_ptr());
        (
            if get.is_null() {
                None
            } else {
                Some(std::mem::transmute(get))
            },
            if set.is_null() {
                None
            } else {
                Some(std::mem::transmute(set))
            },
        )
    }
}

fn default_output_device() -> u32 {
    let address = AudioObjectPropertyAddress {
        selector: K_AUDIO_HARDWARE_PROPERTY_DEFAULT_OUTPUT_DEVICE,
        scope: K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL,
        element: K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
    };
    let mut device = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    unsafe {
        AudioObjectGetPropertyData(
            K_AUDIO_OBJECT_SYSTEM_OBJECT,
            &address,
            0,
            ptr::null(),
            &mut size,
            &mut device as *mut u32 as *mut c_void,
        );
    }
    device
}

pub fn volume() -> f32 {
    let device = default_output_device();
    if device == 0 {
        return 0.0;
    }
    let address = AudioObjectPropertyAddress {
        selector: K_AUDIO_DEVICE_PROPERTY_VOLUME_SCALAR,
        scope: K_AUDIO_DEVICE_PROPERTY_SCOPE_OUTPUT,
        element: K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
    };
    let mut volume = 0f32;
    let mut size = std::mem::size_of::<f32>() as u32;
    unsafe {
        AudioObjectGetPropertyData(
            device,
            &address,
            0,
            ptr::null(),
            &mut size,
            &mut volume as *mut f32 as *mut c_void,
        );
    }
    volume
}

pub fn set_volume(value: f32) {
    let device = default_output_device();
    if device == 0 {
        return;
    }
    let address = AudioObjectPropertyAddress {
        selector: K_AUDIO_DEVICE_PROPERTY_VOLUME_SCALAR,
        scope: K_AUDIO_DEVICE_PROPERTY_SCOPE_OUTPUT,
        element: K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
    };
    let volume = value.clamp(0.0, 1.0);
    unsafe {
        AudioObjectSetPropertyData(
            device,
            &address,
            0,
            ptr::null(),
            std::mem::size_of::<f32>() as u32,
            &volume as *const f32 as *const c_void,
        );
    }
}

pub fn nudge_volume(delta: f32) {
    set_volume(volume() + delta);
}

pub fn is_muted() -> bool {
    let device = default_output_device();
    if device == 0 {
        return false;
    }
    let address = AudioObjectPropertyAddress {
        selector: K_AUDIO_DEVICE_PROPERTY_MUTE,
        scope: K_AUDIO_DEVICE_PROPERTY_SCOPE_OUTPUT,
        element: K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
    };
    let mut muted = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    unsafe {
        AudioObjectGetPropertyData(
            device,
            &address,
            0,
            ptr::null(),
            &mut size,
            &mut muted as *mut u32 as *mut c_void,
        );
    }
    muted != 0
}

pub fn set_muted(muted: bool) {
    let device = default_output_device();
    if device == 0 {
        return;
    }
    let address = AudioObjectPropertyAddress {
        selector: K_AUDIO_DEVICE_PROPERTY_MUTE,
        scope: K_AUDIO_DEVICE_PROPERTY_SCOPE_OUTPUT,
        element: K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
    };
    let value: u32 = if muted { 1 } else { 0 };
    unsafe {
        AudioObjectSetPropertyData(
            device,
            &address,
            0,
            ptr::null(),
            std::mem::size_of::<u32>() as u32,
            &value as *const u32 as *const c_void,
        );
    }
}

pub fn toggle_mute() {
    set_muted(!is_muted());
}

pub fn brightness() -> f32 {
    let (get, _) = display_services();
    if let Some(get) = get {
        let mut value = 0f32;
        let status = unsafe { get(CGMainDisplayID(), &mut value) };
        if status == 0 {
            return value;
        }
    }
    0.5
}

pub fn set_brightness(value: f32) {
    let (_, set) = display_services();
    let clamped = value.clamp(0.0, 1.0);
    let ok = set
        .map(|set| unsafe { set(CGMainDisplayID(), clamped) == 0 })
        .unwrap_or(false);
    if !ok {
        post_media_key(if clamped > brightness() {
            NX_KEYTYPE_BRIGHTNESS_UP
        } else {
            NX_KEYTYPE_BRIGHTNESS_DOWN
        });
    }
}

pub fn nudge_brightness(delta: f32) {
    set_brightness(brightness() + delta);
}

pub fn nudge_keyboard_brightness(up: bool) {
    post_media_key(if up {
        NX_KEYTYPE_ILLUMINATION_UP
    } else {
        NX_KEYTYPE_ILLUMINATION_DOWN
    });
}

pub fn play_pause() {
    post_media_key(NX_KEYTYPE_PLAY);
}
pub fn next_track() {
    post_media_key(NX_KEYTYPE_NEXT);
}
pub fn previous_track() {
    post_media_key(NX_KEYTYPE_PREVIOUS);
}

pub fn post_media_key(key: i32) {
    post_media_key_edge(key, true);
    post_media_key_edge(key, false);
}

fn post_media_key_edge(key: i32, down: bool) {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    use objc2_app_kit::NSEvent;
    use objc2_foundation::{NSInteger, NSPoint};

    let flags: usize = if down { 0xA00 } else { 0xB00 };
    let data1 = ((key << 16) | ((if down { 0xA } else { 0xB }) << 8)) as NSInteger;
    unsafe {
        let event: *mut AnyObject = msg_send![
            objc2::class!(NSEvent),
            otherEventWithType: 14usize, // NSEventTypeSystemDefined
            location: NSPoint::new(0.0, 0.0),
            modifierFlags: flags,
            timestamp: 0.0f64,
            windowNumber: 0isize,
            context: ptr::null::<AnyObject>(),
            subtype: 8i16,
            data1: data1,
            data2: -1isize
        ];
        if !event.is_null() {
            let cg: *mut AnyObject = msg_send![event, CGEvent];
            if !cg.is_null() {
                let _: () = msg_send![cg, post: 0u32]; // kCGHIDEventTap
            }
        }
        let _ = NSEvent::mouseLocation();
    }
}

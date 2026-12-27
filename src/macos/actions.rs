use crate::macos::system;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSString, NSURL};
use openpad_core::{PadAction, ShortcutModifiers};
use std::process::Command;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventCreateKeyboardEvent(
        source: *const std::ffi::c_void,
        key: u16,
        down: bool,
    ) -> *mut std::ffi::c_void;
    fn CGEventSetFlags(event: *mut std::ffi::c_void, flags: u64);
    fn CGEventKeyboardSetUnicodeString(
        event: *mut std::ffi::c_void,
        length: usize,
        string: *const u16,
    );
    fn CGEventPost(tap: u32, event: *mut std::ffi::c_void);
    fn CGEventCreateScrollWheelEvent(
        source: *const std::ffi::c_void,
        units: u32,
        wheel_count: u32,
        wheel1: i32,
        wheel2: i32,
    ) -> *mut std::ffi::c_void;
    fn CGEventSetIntegerValueField(event: *mut std::ffi::c_void, field: u32, value: i64);
    fn CFRelease(cf: *mut std::ffi::c_void);
}

const HID_TAP: u32 = 0;
const FLAG_COMMAND: u64 = 0x0010_0000;
const FLAG_OPTION: u64 = 0x0008_0000;
const FLAG_CONTROL: u64 = 0x0004_0000;
const FLAG_SHIFT: u64 = 0x0002_0000;
const FLAG_FN: u64 = 0x0080_0000;
const SCROLL_UNIT_PIXEL: u32 = 0;
const SCROLL_EVENT_IS_CONTINUOUS: u32 = 88;

pub fn perform(action: &PadAction) {
    match action {
        PadAction::None => {}
        PadAction::PlayPause => system::play_pause(),
        PadAction::NextTrack => system::next_track(),
        PadAction::PreviousTrack => system::previous_track(),
        PadAction::VolumeUp => system::nudge_volume(0.0625),
        PadAction::VolumeDown => system::nudge_volume(-0.0625),
        PadAction::VolumeSet(value) => system::set_volume(*value as f32),
        PadAction::Mute => system::toggle_mute(),
        PadAction::BrightnessUp => system::nudge_brightness(0.0625),
        PadAction::BrightnessDown => system::nudge_brightness(-0.0625),
        PadAction::BrightnessSet(value) => system::set_brightness(*value as f32),
        PadAction::KeyboardBrightnessUp => system::nudge_keyboard_brightness(true),
        PadAction::KeyboardBrightnessDown => system::nudge_keyboard_brightness(false),
        PadAction::SleepDisplay => run("/usr/bin/pmset", &["displaysleepnow"]),
        PadAction::LockScreen => post_shortcut(
            12,
            ShortcutModifiers::COMMAND.union(ShortcutModifiers::CONTROL),
        ),
        PadAction::Screenshot => post_shortcut(
            21,
            ShortcutModifiers::COMMAND.union(ShortcutModifiers::SHIFT),
        ),
        PadAction::MissionControl => open_path("/System/Applications/Mission Control.app"),
        PadAction::AppWindows => post_shortcut(125, ShortcutModifiers::CONTROL),
        PadAction::ShowDesktop => post_shortcut(103, ShortcutModifiers::FUNCTION),
        PadAction::Spotlight => post_shortcut(49, ShortcutModifiers::COMMAND),
        PadAction::Copy => post_shortcut(8, ShortcutModifiers::COMMAND),
        PadAction::Paste => post_shortcut(9, ShortcutModifiers::COMMAND),
        PadAction::Cut => post_shortcut(7, ShortcutModifiers::COMMAND),
        PadAction::Undo => post_shortcut(6, ShortcutModifiers::COMMAND),
        PadAction::Redo => post_shortcut(
            6,
            ShortcutModifiers::COMMAND.union(ShortcutModifiers::SHIFT),
        ),
        PadAction::SelectAll => post_shortcut(0, ShortcutModifiers::COMMAND),
        PadAction::NewTab => post_shortcut(17, ShortcutModifiers::COMMAND),
        PadAction::CloseTab => post_shortcut(13, ShortcutModifiers::COMMAND),
        PadAction::NextTab => post_shortcut(48, ShortcutModifiers::CONTROL),
        PadAction::PreviousTab => post_shortcut(
            48,
            ShortcutModifiers::CONTROL.union(ShortcutModifiers::SHIFT),
        ),
        PadAction::Back => post_shortcut(33, ShortcutModifiers::COMMAND),
        PadAction::Forward => post_shortcut(30, ShortcutModifiers::COMMAND),
        PadAction::Reload => post_shortcut(15, ShortcutModifiers::COMMAND),
        PadAction::Minimize => post_shortcut(46, ShortcutModifiers::COMMAND),
        PadAction::FullScreen => post_shortcut(
            3,
            ShortcutModifiers::COMMAND.union(ShortcutModifiers::CONTROL),
        ),
        PadAction::SwitchToLastApp => post_shortcut(48, ShortcutModifiers::COMMAND),
        PadAction::OpenApplication {
            bundle_identifier, ..
        } => open_bundle(bundle_identifier),
        PadAction::OpenFile(path) | PadAction::OpenFolder(path) => open_path(path),
        PadAction::OpenURL(url) => open_url(url),
        PadAction::KeyboardShortcut {
            key_code,
            modifiers,
        } => post_shortcut(*key_code, *modifiers),
        PadAction::Scroll { dx, dy } => post_scroll(*dx, *dy),
        PadAction::TypeText(text) => type_text(text),
        PadAction::RunShortcut(name) => run("/usr/bin/shortcuts", &["run", name]),
        PadAction::RunShellCommand(command) => run("/bin/zsh", &["-lc", command]),
    }
}

pub fn post_scroll(dx: f64, dy: f64) {
    let wheel_y = dy.round() as i32;
    let wheel_x = dx.round() as i32;
    if wheel_x == 0 && wheel_y == 0 {
        return;
    }
    unsafe {
        let event =
            CGEventCreateScrollWheelEvent(std::ptr::null(), SCROLL_UNIT_PIXEL, 2, wheel_y, wheel_x);
        if !event.is_null() {
            CGEventSetIntegerValueField(event, SCROLL_EVENT_IS_CONTINUOUS, 1);
            CGEventPost(HID_TAP, event);
            CFRelease(event);
        }
    }
}

pub fn post_shortcut(key_code: u16, modifiers: ShortcutModifiers) {
    let flags = cg_flags(modifiers);
    unsafe {
        let down = CGEventCreateKeyboardEvent(std::ptr::null(), key_code, true);
        let up = CGEventCreateKeyboardEvent(std::ptr::null(), key_code, false);
        if !down.is_null() {
            CGEventSetFlags(down, flags);
            CGEventPost(HID_TAP, down);
            CFRelease(down);
        }
        if !up.is_null() {
            CGEventSetFlags(up, flags);
            CGEventPost(HID_TAP, up);
            CFRelease(up);
        }
    }
}

fn cg_flags(modifiers: ShortcutModifiers) -> u64 {
    let mut flags = 0;
    if modifiers.contains(ShortcutModifiers::COMMAND) {
        flags |= FLAG_COMMAND;
    }
    if modifiers.contains(ShortcutModifiers::OPTION) {
        flags |= FLAG_OPTION;
    }
    if modifiers.contains(ShortcutModifiers::CONTROL) {
        flags |= FLAG_CONTROL;
    }
    if modifiers.contains(ShortcutModifiers::SHIFT) {
        flags |= FLAG_SHIFT;
    }
    if modifiers.contains(ShortcutModifiers::FUNCTION) {
        flags |= FLAG_FN;
    }
    flags
}

fn type_text(text: &str) {
    for scalar in text.encode_utf16() {
        unsafe {
            let down = CGEventCreateKeyboardEvent(std::ptr::null(), 0, true);
            let up = CGEventCreateKeyboardEvent(std::ptr::null(), 0, false);
            let chars = [scalar];
            if !down.is_null() {
                CGEventKeyboardSetUnicodeString(down, 1, chars.as_ptr());
                CGEventPost(HID_TAP, down);
                CFRelease(down);
            }
            if !up.is_null() {
                CGEventKeyboardSetUnicodeString(up, 1, chars.as_ptr());
                CGEventPost(HID_TAP, up);
                CFRelease(up);
            }
        }
    }
}

fn open_bundle(bundle: &str) {
    let workspace = NSWorkspace::sharedWorkspace();
    if let Some(url) = workspace.URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle))
    {
        let _ = workspace.openURL(&url);
    }
}

fn open_path(path: &str) {
    let workspace = NSWorkspace::sharedWorkspace();
    let url = NSURL::fileURLWithPath(&NSString::from_str(path));
    let _ = workspace.openURL(&url);
}

fn open_url(string: &str) {
    if let Some(url) = NSURL::URLWithString(&NSString::from_str(string)) {
        let _ = NSWorkspace::sharedWorkspace().openURL(&url);
    }
}

fn run(launch: &str, args: &[&str]) {
    let _ = Command::new(launch).args(args).spawn();
}

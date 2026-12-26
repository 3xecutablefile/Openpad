use core_foundation::base::TCFType;
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::CFDictionary;
use core_foundation::string::CFString;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{ns_string, NSURL};

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: core_foundation::dictionary::CFDictionaryRef) -> bool;
}

pub fn is_trusted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

pub fn prompt_if_needed() {
    let key = CFString::new("AXTrustedCheckOptionPrompt");
    let value = CFBoolean::true_value();
    let dict = CFDictionary::from_CFType_pairs(&[(key.as_CFType(), value.as_CFType())]);
    unsafe {
        AXIsProcessTrustedWithOptions(dict.as_concrete_TypeRef());
    }
}

pub fn open_system_settings() {
    let candidates = [
        "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility",
        "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_Accessibility",
    ];
    let workspace = NSWorkspace::sharedWorkspace();
    for candidate in candidates {
        if let Some(url) = NSURL::URLWithString(&objc2_foundation::NSString::from_str(candidate)) {
            if workspace.openURL(&url) {
                return;
            }
        }
    }
    if let Some(url) = NSURL::fileURLWithPath(ns_string!("/System/Applications/System Settings.app")) {
        let _ = workspace.openURL(&url);
    }
}

pub fn guidance() -> &'static str {
    let version = macos_major_minor();
    if version.0 > 27 || (version.0 == 27 && version.1 >= 3) {
        "On macOS 27.3 and later, open System Settings → Privacy & Security → System & App Protection Override and enable OpenPad."
    } else if version.0 >= 27 {
        "On macOS 27.0–27.2, open System Settings → Device Control and Data Access and enable OpenPad."
    } else {
        "On macOS 14–26, open System Settings → Privacy & Security → Accessibility and enable OpenPad. This lets OpenPad freeze the pointer, hide clicks, and send keyboard shortcuts while the pad is active."
    }
}

fn macos_major_minor() -> (i64, i64) {
    let info = objc2_foundation::NSProcessInfo::processInfo();
    let version = info.operatingSystemVersion();
    (version.majorVersion as i64, version.minorVersion as i64)
}

use std::fmt::Write as _;
use std::panic::PanicHookInfo;

/// Format a panic so stripped release builds still show the message and location.
pub fn format_panic(info: &PanicHookInfo<'_>) -> String {
    let mut out = String::from("OpenPad panic");
    if let Some(location) = info.location() {
        let _ = write!(
            out,
            " at {}:{}:{}",
            location.file(),
            location.line(),
            location.column()
        );
    }
    out.push_str(": ");
    if let Some(message) = info.payload().downcast_ref::<&str>() {
        out.push_str(message);
    } else if let Some(message) = info.payload().downcast_ref::<String>() {
        out.push_str(message);
    } else {
        out.push_str("unknown panic payload");
    }
    out
}

/// `SMAppService.mainApp` is nullable. Launch must treat nil as "unavailable".
pub fn login_service_available(main_app_is_some: bool) -> bool {
    main_app_is_some
}

use openpad_core::{format_panic, login_service_available};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn nil_login_service_is_not_fatal() {
    assert!(!login_service_available(false));
    assert!(login_service_available(true));
}

#[test]
fn panic_formatter_includes_message_and_location() {
    let panicked = catch_unwind(AssertUnwindSafe(|| {
        panic!("launch boom");
    }));
    assert!(panicked.is_err());

    // format_panic needs a PanicHookInfo, which is only available inside a hook.
    let captured = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let captured_hook = captured.clone();
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        *captured_hook.lock().unwrap() = format_panic(info);
    }));
    let _ = catch_unwind(AssertUnwindSafe(|| {
        panic!("launch boom");
    }));
    std::panic::set_hook(previous);

    let text = captured.lock().unwrap().clone();
    assert!(text.contains("OpenPad panic"), "{text}");
    assert!(text.contains("launch boom"), "{text}");
    assert!(text.contains("launch.rs"), "{text}");
}

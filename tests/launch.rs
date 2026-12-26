use openpad_core::{
    format_caught_panic, format_panic, login_service_available, should_sync_login_item_on_launch,
};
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

#[test]
fn launch_skips_login_item_sync_when_disabled() {
    assert!(!should_sync_login_item_on_launch(false));
    assert!(should_sync_login_item_on_launch(true));
}

#[test]
fn caught_panic_keeps_the_original_message() {
    let payload: Box<dyn std::any::Any + Send> = Box::new("launch boom");
    assert_eq!(
        format_caught_panic(payload.as_ref()),
        "OpenPad caught panic: launch boom"
    );
}

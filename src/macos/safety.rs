use std::panic::{catch_unwind, AssertUnwindSafe};

pub fn log_line(message: &str) {
    eprintln!("{message}");
    if let Some(home) = std::env::var_os("HOME") {
        let dir = std::path::PathBuf::from(home).join("Library/Logs");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("OpenPad.log");
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            use std::io::Write;
            let _ = writeln!(file, "{message}");
        }
    }
}

pub fn guard(label: &str, f: impl FnOnce()) {
    let result = catch_unwind(AssertUnwindSafe(|| {
        objc2::exception::catch(AssertUnwindSafe(f))
    }));
    match result {
        Ok(Ok(())) => {}
        Ok(Err(exception)) => {
            let detail = exception
                .as_ref()
                .map(|exception| format!("{exception:?}"))
                .unwrap_or_else(|| "nil NSException".into());
            log_line(&format!("OpenPad {label} raised NSException: {detail}"));
        }
        Err(payload) => {
            log_line(&openpad_core::format_caught_panic(payload.as_ref()));
            log_line(&format!("OpenPad {label} stopped after a Rust panic"));
        }
    }
}

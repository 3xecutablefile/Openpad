mod actions;
mod app;
mod safety;
mod event_tap;
mod hud;
mod multitouch;
mod permissions;
mod store;
mod system;
mod window;

pub fn run() {
    app::run();
}

pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let message = openpad_core::format_panic(info);
        eprintln!("{message}");
        if let Some(home) = std::env::var_os("HOME") {
            let dir = std::path::PathBuf::from(home).join("Library/Logs");
            let _ = std::fs::create_dir_all(&dir);
            let path = dir.join("OpenPad.log");
            if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                use std::io::Write;
                let _ = writeln!(file, "{message}");
            }
        }
    }));
}

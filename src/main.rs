#[cfg(target_os = "macos")]
mod macos;

fn main() {
    #[cfg(target_os = "macos")]
    {
        macos::install_panic_hook();
        macos::run();
    }

    #[cfg(not(target_os = "macos"))]
    {
        eprintln!("OpenPad is a macOS app. Build it on macOS 14 or later.");
        std::process::exit(1);
    }
}

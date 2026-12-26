fn main() {
    println!("cargo:rerun-if-changed=src/macos/login_item.m");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    cc::Build::new()
        .file("src/macos/login_item.m")
        .flag("-fobjc-arc")
        .flag("-fobjc-exceptions")
        .compile("openpad_login_item");
    println!("cargo:rustc-link-lib=framework=Foundation");
    println!("cargo:rustc-link-lib=framework=ServiceManagement");
}

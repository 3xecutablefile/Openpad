use crate::macos::safety;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send, sel, MainThreadMarker};
use objc2_foundation::{ns_string, NSString};
use openpad_core::{UpdateCatalog, UpdateError};
use std::fs;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::thread;

static STATUS: Mutex<String> = Mutex::new(String::new());

static CHECK_IN_FLIGHT: AtomicBool = AtomicBool::new(false);
static APPLY_IN_FLIGHT: AtomicBool = AtomicBool::new(false);
static DEFERRED_UPDATE_VERSION: Mutex<Option<String>> = Mutex::new(None);

const ALERT_FIRST_BUTTON: isize = 1000;
const ALERT_SECOND_BUTTON: isize = 1001;
const ALERT_THIRD_BUTTON: isize = 1002;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UpdatePromptChoice {
    Install,
    Later,
    Skip,
}

pub fn current_version() -> String {
    bundle_version().unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string())
}

pub fn status() -> String {
    STATUS
        .lock()
        .ok()
        .map(|slot| {
            if slot.is_empty() {
                "Ready".into()
            } else {
                slot.clone()
            }
        })
        .unwrap_or_else(|| "Ready".into())
}

fn set_status(message: impl Into<String>) {
    if let Ok(mut slot) = STATUS.lock() {
        *slot = message.into();
    }
}

pub fn check_on_launch(enabled: bool) {
    if enabled {
        check(false);
    }
}

pub fn check_manual() {
    check(true);
}

fn check(manual: bool) {
    if CHECK_IN_FLIGHT.swap(true, Ordering::SeqCst) {
        return;
    }
    set_status("Checking…");
    crate::macos::window::refresh_if_visible();
    thread::spawn(move || {
        let result = fetch_latest();
        CHECK_IN_FLIGHT.store(false, Ordering::SeqCst);
        dispatch_main(move || present_result(result, manual));
    });
}

fn fetch_latest() -> Result<openpad_core::ReleaseInfo, String> {
    let body = curl_text(UpdateCatalog::LATEST_RELEASE_URL)?;
    UpdateCatalog::parse_latest_release(body.as_bytes()).map_err(|error| error.to_string())
}

fn present_result(result: Result<openpad_core::ReleaseInfo, String>, manual: bool) {
    match result {
        Ok(release) => {
            if UpdateCatalog::is_newer(&current_version(), &release.version) {
                set_status(format!("OpenPad {} is available", release.version));
                crate::macos::window::refresh_if_visible();
                let skipped = crate::macos::store::load().skipped_update_version;
                let deferred = deferred_update_version();
                if UpdateCatalog::should_prompt_for_update(
                    &current_version(),
                    &release.version,
                    skipped.as_deref(),
                    deferred.as_deref(),
                    manual,
                ) {
                    match confirm_update(&release.version) {
                        UpdatePromptChoice::Install => apply_update(release),
                        UpdatePromptChoice::Later => remember_deferred_version(&release.version),
                        UpdatePromptChoice::Skip => skip_update_version(&release.version),
                    }
                }
            } else {
                set_status(format!("Up to date ({})", current_version()));
                crate::macos::window::refresh_if_visible();
                if manual {
                    alert(
                        "OpenPad is up to date",
                        &format!("Version {} is the latest release.", current_version()),
                    );
                }
            }
        }
        Err(error) => {
            set_status("Could not check for updates");
            crate::macos::window::refresh_if_visible();
            safety::log_line(&format!("OpenPad update check failed: {error}"));
            if manual {
                alert("Could not check for updates", &error);
            }
        }
    }
}

fn confirm_update(version: &str) -> UpdatePromptChoice {
    match alert_buttons(
        &format!("OpenPad {version} is available"),
        "Download the GitHub release, verify SHA256SUMS.txt, and replace this copy of OpenPad?",
        "Install Update",
        Some("Later"),
        Some("Skip This Version"),
    ) {
        ALERT_FIRST_BUTTON => UpdatePromptChoice::Install,
        ALERT_THIRD_BUTTON => UpdatePromptChoice::Skip,
        ALERT_SECOND_BUTTON => UpdatePromptChoice::Later,
        _ => UpdatePromptChoice::Later,
    }
}

fn deferred_update_version() -> Option<String> {
    DEFERRED_UPDATE_VERSION
        .lock()
        .ok()
        .and_then(|slot| slot.clone())
}

fn remember_deferred_version(version: &str) {
    if let Ok(mut slot) = DEFERRED_UPDATE_VERSION.lock() {
        *slot = Some(version.to_string());
    }
    set_status(format!("OpenPad {version} is available"));
}

fn skip_update_version(version: &str) {
    remember_deferred_version(version);
    let mut settings = crate::macos::store::load();
    settings.skipped_update_version = Some(version.to_string());
    crate::macos::store::save(&settings);
    set_status(format!("Skipping OpenPad {version}"));
}

fn apply_update(release: openpad_core::ReleaseInfo) {
    if APPLY_IN_FLIGHT.swap(true, Ordering::SeqCst) {
        return;
    }
    thread::spawn(move || {
        let result = install_release(&release);
        APPLY_IN_FLIGHT.store(false, Ordering::SeqCst);
        dispatch_main(move || match result {
            Ok(()) => {
                if let Err(error) = relaunch() {
                    safety::log_line(&format!("OpenPad relaunch failed: {error}"));
                    alert(
                        "Update installed",
                        &format!(
                            "OpenPad was updated, but it could not relaunch automatically: {error}"
                        ),
                    );
                }
            }
            Err(error) => {
                safety::log_line(&format!("OpenPad update failed: {error}"));
                alert("Update failed", &error);
            }
        });
    });
}

fn install_release(release: &openpad_core::ReleaseInfo) -> Result<(), String> {
    let bundle = current_bundle().ok_or_else(|| {
        "OpenPad is not running from an app bundle, so it cannot replace itself.".to_string()
    })?;
    let work = std::env::temp_dir().join(format!("OpenPad-update-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).map_err(|error| error.to_string())?;
    let zip_path = work.join(UpdateCatalog::ZIP_NAME);
    let sums_path = work.join(UpdateCatalog::SUMS_NAME);
    curl_file(&release.sums_url, &sums_path)?;
    curl_file(&release.zip_url, &zip_path)?;
    let sums = fs::read_to_string(&sums_path).map_err(|error| error.to_string())?;
    let parsed =
        UpdateCatalog::parse_sha256sums(&sums).map_err(|error: UpdateError| error.to_string())?;
    let expected = parsed
        .get(UpdateCatalog::ZIP_NAME)
        .ok_or_else(|| "SHA256SUMS.txt does not list OpenPad.app.zip".to_string())?;
    let bytes = fs::read(&zip_path).map_err(|error| error.to_string())?;
    let actual = UpdateCatalog::sha256_hex(&bytes);
    if !UpdateCatalog::checksums_match(expected, &actual) {
        return Err("SHA256SUMS.txt did not match OpenPad.app.zip".into());
    }
    let extract = work.join("extract");
    fs::create_dir_all(&extract).map_err(|error| error.to_string())?;
    let status = Command::new("/usr/bin/ditto")
        .args(["-x", "-k"])
        .arg(&zip_path)
        .arg(&extract)
        .status()
        .map_err(|error| error.to_string())?;
    if !status.success() {
        return Err("Could not unpack OpenPad.app.zip".into());
    }
    let unpacked = extract.join("OpenPad.app");
    if !unpacked.join("Contents/MacOS/OpenPad").exists() {
        return Err("The update archive did not contain OpenPad.app".into());
    }
    let plist_path = unpacked.join("Contents/Info.plist");
    let plist = fs::read_to_string(&plist_path)
        .map_err(|error| format!("Could not read the update Info.plist: {error}"))?;
    UpdateCatalog::validate_unpacked_bundle(&plist, &release.version, &current_version())?;
    replace_bundle(&unpacked, &bundle)?;
    match Command::new("/usr/bin/xattr")
        .args(["-cr"])
        .arg(&bundle)
        .status()
    {
        Ok(status) if status.success() => {}
        Ok(status) => {
            safety::log_line(&format!(
                "OpenPad update installed, but xattr -cr exited with {status}"
            ));
        }
        Err(error) => {
            safety::log_line(&format!(
                "OpenPad update installed, but xattr -cr could not run: {error}"
            ));
        }
    }
    let _ = fs::remove_dir_all(&work);
    Ok(())
}

fn replace_bundle(source: &Path, destination: &Path) -> Result<(), String> {
    UpdateCatalog::replace_bundle_with(source, destination, |source, destination| {
        let status = Command::new("/usr/bin/ditto")
            .arg(source)
            .arg(destination)
            .status()
            .map_err(|error| error.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err("Could not install the new OpenPad.app".into())
        }
    })
}

fn relaunch() -> Result<(), String> {
    let bundle = current_bundle().ok_or_else(|| {
        "OpenPad is not running from an app bundle, so it cannot relaunch itself.".to_string()
    })?;
    spawn_relaunch_helper(&bundle)?;
    if let Some(mtm) = MainThreadMarker::new() {
        objc2_app_kit::NSApplication::sharedApplication(mtm).terminate(None);
    }
    Ok(())
}

fn spawn_relaunch_helper(bundle: &Path) -> Result<(), String> {
    let (program, args) =
        UpdateCatalog::relaunch_helper_command(std::process::id(), &bundle.to_string_lossy());
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    command
        .spawn()
        .map_err(|error| format!("Could not start the relaunch helper: {error}"))?;
    Ok(())
}

fn curl_text(url: &str) -> Result<String, String> {
    let output = Command::new("/usr/bin/curl")
        .args([
            "-fsSL",
            "--max-time",
            "20",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: OpenPad",
            url,
        ])
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err("GitHub release lookup failed".into());
    }
    String::from_utf8(output.stdout).map_err(|error| error.to_string())
}

fn curl_file(url: &str, path: &Path) -> Result<(), String> {
    let status = Command::new("/usr/bin/curl")
        .args([
            "-fsSL",
            "--max-time",
            "60",
            "-H",
            "User-Agent: OpenPad",
            "-o",
        ])
        .arg(path)
        .arg(url)
        .status()
        .map_err(|error| error.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("Download failed for {url}"))
    }
}

fn bundle_version() -> Option<String> {
    unsafe {
        let bundle: Option<Retained<AnyObject>> = msg_send![class!(NSBundle), mainBundle];
        let bundle = bundle?;
        let responds: bool = msg_send![&bundle, respondsToSelector: sel!(infoDictionary)];
        if !responds {
            return None;
        }
        let info: Option<Retained<AnyObject>> = msg_send![&bundle, infoDictionary];
        let info = info?;
        let value: Option<Retained<NSString>> =
            msg_send![&info, objectForKey: ns_string!("CFBundleShortVersionString")];
        value.map(|value| value.to_string())
    }
}

fn current_bundle() -> Option<PathBuf> {
    unsafe {
        let bundle: Option<Retained<AnyObject>> = msg_send![class!(NSBundle), mainBundle];
        let bundle = bundle?;
        let responds: bool = msg_send![&bundle, respondsToSelector: sel!(bundlePath)];
        if !responds {
            return None;
        }
        let path: Option<Retained<NSString>> = msg_send![&bundle, bundlePath];
        let bundle_path = PathBuf::from(path?.to_string());
        if bundle_path.extension().and_then(|ext| ext.to_str()) == Some("app") {
            Some(bundle_path)
        } else {
            None
        }
    }
}

fn alert(title: &str, message: &str) {
    let _ = alert_buttons(title, message, "OK", None, None);
}

fn alert_buttons(
    title: &str,
    message: &str,
    primary: &str,
    secondary: Option<&str>,
    tertiary: Option<&str>,
) -> isize {
    unsafe {
        let alert: Option<Retained<AnyObject>> = msg_send![class!(NSAlert), new];
        let Some(alert) = alert else {
            return 0;
        };
        let _: () = msg_send![&alert, setMessageText: &*NSString::from_str(title)];
        let _: () = msg_send![&alert, setInformativeText: &*NSString::from_str(message)];
        let _: Option<Retained<AnyObject>> =
            msg_send![&alert, addButtonWithTitle: &*NSString::from_str(primary)];
        if let Some(secondary) = secondary {
            let _: Option<Retained<AnyObject>> =
                msg_send![&alert, addButtonWithTitle: &*NSString::from_str(secondary)];
        }
        if let Some(tertiary) = tertiary {
            let _: Option<Retained<AnyObject>> =
                msg_send![&alert, addButtonWithTitle: &*NSString::from_str(tertiary)];
        }
        msg_send![&alert, runModal]
    }
}

fn dispatch_main(work: impl FnOnce() + Send + 'static) {
    // Double-box so dispatch_async_f can carry a thin pointer to a trait object.
    let boxed: Box<Box<dyn FnOnce() + Send>> = Box::new(Box::new(work));
    unsafe {
        dispatch_async_f(
            std::ptr::addr_of!(_dispatch_main_q) as *mut std::ffi::c_void,
            Box::into_raw(boxed) as *mut std::ffi::c_void,
            Some(run_main_work),
        );
    }
}

extern "C" fn run_main_work(context: *mut std::ffi::c_void) {
    if context.is_null() {
        return;
    }
    let work = unsafe { Box::from_raw(context as *mut Box<dyn FnOnce() + Send>) };
    safety::guard("updateMain", *work);
}

#[link(name = "System", kind = "dylib")]
extern "C" {
    static _dispatch_main_q: std::ffi::c_void;
    fn dispatch_async_f(
        queue: *mut std::ffi::c_void,
        context: *mut std::ffi::c_void,
        work: Option<extern "C" fn(*mut std::ffi::c_void)>,
    );
}

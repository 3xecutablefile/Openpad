use openpad_core::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const LATEST: &str = r#"{
  "tag_name": "v0.3.3",
  "html_url": "https://github.com/3xecutablefile/Openpad/releases/tag/v0.3.3",
  "assets": [
    {
      "name": "OpenPad.app.zip",
      "browser_download_url": "https://github.com/3xecutablefile/Openpad/releases/download/v0.3.3/OpenPad.app.zip"
    },
    {
      "name": "OpenPad.dmg",
      "browser_download_url": "https://github.com/3xecutablefile/Openpad/releases/download/v0.3.3/OpenPad.dmg"
    },
    {
      "name": "SHA256SUMS.txt",
      "browser_download_url": "https://github.com/3xecutablefile/Openpad/releases/download/v0.3.3/SHA256SUMS.txt"
    }
  ]
}"#;

#[test]
fn parses_latest_github_release_assets() {
    let release = UpdateCatalog::parse_latest_release(LATEST.as_bytes()).unwrap();
    assert_eq!(release.tag, "v0.3.3");
    assert_eq!(release.version, "0.3.3");
    assert!(release.zip_url.ends_with("OpenPad.app.zip"));
    assert!(release.sums_url.ends_with("SHA256SUMS.txt"));
}

#[test]
fn newer_release_is_detected() {
    assert!(UpdateCatalog::is_newer("0.3.2", "0.3.3"));
    assert!(UpdateCatalog::is_newer("v0.3.2", "v0.4.0"));
    assert!(!UpdateCatalog::is_newer("0.3.3", "0.3.3"));
    assert!(!UpdateCatalog::is_newer("0.3.4", "0.3.3"));
}

#[test]
fn sha256sums_are_parsed_and_verified() {
    let sums = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  OpenPad.dmg\nbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb  OpenPad.app.zip\n";
    let parsed = UpdateCatalog::parse_sha256sums(sums).unwrap();
    assert_eq!(
        parsed.get("OpenPad.app.zip").map(String::as_str),
        Some("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")
    );
    assert!(UpdateCatalog::checksums_match(
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        "BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB"
    ));
    assert!(!UpdateCatalog::checksums_match(
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"
    ));
}

#[test]
fn release_without_zip_or_sums_is_rejected() {
    let json = br#"{ "tag_name": "v9.9.9", "assets": [ { "name": "notes.txt", "browser_download_url": "https://example.com/notes.txt" } ] }"#;
    assert!(UpdateCatalog::parse_latest_release(json).is_err());
}

#[test]
fn sha256_hex_matches_known_digest() {
    assert_eq!(
        UpdateCatalog::sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        UpdateCatalog::sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let digest = UpdateCatalog::sha256_hex(b"OpenPad");
    assert_eq!(digest.len(), 64);
    assert_eq!(digest, UpdateCatalog::sha256_hex(b"OpenPad"));
    assert_ne!(digest, UpdateCatalog::sha256_hex(b"openpad"));
}

fn unique_temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "openpad-update-{label}-{}-{nanos}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_bundle(path: &Path, marker: &str) {
    fs::create_dir_all(path.join("Contents/MacOS")).unwrap();
    fs::write(path.join("Contents/MacOS/OpenPad"), marker).unwrap();
    fs::write(
        path.join("Contents/Info.plist"),
        sample_plist("app.openpad.OpenPad", "0.4.0"),
    )
    .unwrap();
}

fn sample_plist(bundle_id: &str, version: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleIdentifier</key>
	<string>{bundle_id}</string>
	<key>CFBundleShortVersionString</key>
	<string>{version}</string>
</dict>
</plist>
"#
    )
}

fn read_marker(bundle: &Path) -> String {
    fs::read_to_string(bundle.join("Contents/MacOS/OpenPad")).unwrap()
}

#[test]
fn failed_copy_restores_the_original_bundle() {
    let root = unique_temp_dir("restore");
    let dest = root.join("OpenPad.app");
    let source = root.join("incoming/OpenPad.app");
    write_bundle(&dest, "original-openpad");
    write_bundle(&source, "new-openpad");

    let result = UpdateCatalog::replace_bundle_with(&source, &dest, |_source, dest| {
        fs::create_dir_all(dest.join("Contents")).unwrap();
        fs::write(dest.join("partial-install"), "broken").unwrap();
        Err("simulated ditto failure".into())
    });

    assert!(result.is_err());
    assert!(dest.exists(), "original app path must still exist");
    assert_eq!(read_marker(&dest), "original-openpad");
    assert!(
        !dest.join("partial-install").exists(),
        "partial new bundle must be removed"
    );
    assert!(
        !UpdateCatalog::bundle_backup_path(&dest).exists(),
        "backup should be renamed back, not left behind or deleted first"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn successful_copy_deletes_backup_only_after_the_swap() {
    let root = unique_temp_dir("swap");
    let dest = root.join("OpenPad.app");
    let source = root.join("incoming/OpenPad.app");
    write_bundle(&dest, "original-openpad");
    write_bundle(&source, "new-openpad");

    UpdateCatalog::replace_bundle_with(&source, &dest, |_source, dest| {
        write_bundle(dest, "new-openpad");
        Ok(())
    })
    .unwrap();

    assert_eq!(read_marker(&dest), "new-openpad");
    assert!(!UpdateCatalog::bundle_backup_path(&dest).exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn unpacked_bundle_accepts_matching_id_and_expected_version() {
    let plist = sample_plist("app.openpad.OpenPad", "0.5.0");
    UpdateCatalog::validate_unpacked_bundle(&plist, "0.5.0", "0.4.0").unwrap();
}

#[test]
fn unpacked_bundle_accepts_semver_newer_than_the_running_version() {
    let plist = sample_plist("app.openpad.OpenPad", "0.5.1");
    UpdateCatalog::validate_unpacked_bundle(&plist, "0.5.0", "0.4.0").unwrap();
}

#[test]
fn unpacked_bundle_rejects_wrong_bundle_id() {
    let plist = sample_plist("com.example.OtherApp", "0.5.0");
    let error = UpdateCatalog::validate_unpacked_bundle(&plist, "0.5.0", "0.4.0").unwrap_err();
    assert!(error.contains("CFBundleIdentifier"), "{error}");
}

#[test]
fn unpacked_bundle_rejects_wrong_or_older_version() {
    let older = sample_plist("app.openpad.OpenPad", "0.3.9");
    let older_error =
        UpdateCatalog::validate_unpacked_bundle(&older, "0.5.0", "0.4.0").unwrap_err();
    assert!(
        older_error.contains("version") || older_error.contains("CFBundleShortVersionString"),
        "{older_error}"
    );

    let same_as_running = sample_plist("app.openpad.OpenPad", "0.4.0");
    assert!(UpdateCatalog::validate_unpacked_bundle(&same_as_running, "0.5.0", "0.4.0").is_err());
}

#[test]
fn unpacked_bundle_rejects_non_semver_version() {
    let plist = sample_plist("app.openpad.OpenPad", "release-candidate");
    assert!(UpdateCatalog::validate_unpacked_bundle(&plist, "0.5.0", "0.4.0").is_err());
}

#[test]
fn relaunch_helper_waits_for_the_current_pid_then_opens_a_new_instance() {
    let (program, args) = UpdateCatalog::relaunch_helper_command(4242, "/Applications/OpenPad.app");
    assert_eq!(program, "/bin/sh");
    assert_eq!(args[0], "-c");
    let script = &args[1];
    assert!(script.contains("kill -0"), "{script}");
    assert!(script.contains("sleep 0.1"), "{script}");
    assert!(
        script.contains("100") || script.contains("10"),
        "helper must time out instead of hanging forever: {script}"
    );
    assert!(script.contains("/usr/bin/open -n"), "{script}");
    assert_eq!(args[2], "_");
    assert_eq!(args[3], "4242");
    assert_eq!(args[4], "/Applications/OpenPad.app");
}

#[test]
fn later_and_skip_suppress_repeat_prompts_for_the_same_version() {
    assert!(UpdateCatalog::should_prompt_for_update(
        "0.4.0", "0.5.0", None, None, false
    ));
    assert!(!UpdateCatalog::should_prompt_for_update(
        "0.4.0",
        "0.5.0",
        Some("0.5.0"),
        None,
        false
    ));
    assert!(!UpdateCatalog::should_prompt_for_update(
        "0.4.0",
        "0.5.0",
        None,
        Some("0.5.0"),
        false
    ));
    assert!(UpdateCatalog::should_prompt_for_update(
        "0.4.0",
        "0.5.0",
        Some("0.5.0"),
        Some("0.5.0"),
        true
    ));
    assert!(!UpdateCatalog::should_prompt_for_update(
        "0.5.0", "0.5.0", None, None, true
    ));
}

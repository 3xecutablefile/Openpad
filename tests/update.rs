use openpad_core::*;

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

use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag: String,
    pub version: String,
    pub zip_url: String,
    pub sums_url: String,
    pub html_url: String,
}

#[derive(Debug)]
pub enum UpdateError {
    Json(serde_json::Error),
    MissingAsset(&'static str),
    InvalidSums,
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(error) => write!(f, "{error}"),
            Self::MissingAsset(name) => write!(f, "Release is missing {name}"),
            Self::InvalidSums => write!(f, "SHA256SUMS.txt is invalid"),
        }
    }
}

impl std::error::Error for UpdateError {}

pub struct UpdateCatalog;

impl UpdateCatalog {
    pub const LATEST_RELEASE_URL: &'static str =
        "https://api.github.com/repos/3xecutablefile/Openpad/releases/latest";
    pub const ZIP_NAME: &'static str = "OpenPad.app.zip";
    pub const SUMS_NAME: &'static str = "SHA256SUMS.txt";
    pub const BUNDLE_IDENTIFIER: &'static str = "app.openpad.OpenPad";
    pub const RELAUNCH_HELPER_TIMEOUT_TICKS: u32 = 100;

    pub fn parse_latest_release(data: &[u8]) -> Result<ReleaseInfo, UpdateError> {
        let raw: GithubRelease = serde_json::from_slice(data).map_err(UpdateError::Json)?;
        let zip_url = asset_url(&raw.assets, Self::ZIP_NAME)
            .ok_or(UpdateError::MissingAsset(Self::ZIP_NAME))?;
        let sums_url = asset_url(&raw.assets, Self::SUMS_NAME)
            .ok_or(UpdateError::MissingAsset(Self::SUMS_NAME))?;
        Ok(ReleaseInfo {
            version: normalize_version(&raw.tag_name),
            tag: raw.tag_name,
            zip_url,
            sums_url,
            html_url: raw.html_url.unwrap_or_default(),
        })
    }

    pub fn is_newer(current: &str, latest: &str) -> bool {
        version_tuple(latest) > version_tuple(current)
    }

    pub fn parse_sha256sums(text: &str) -> Result<HashMap<String, String>, UpdateError> {
        let mut map = HashMap::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let mut parts = line.split_whitespace();
            let Some(hash) = parts.next() else {
                return Err(UpdateError::InvalidSums);
            };
            let Some(name) = parts.next() else {
                return Err(UpdateError::InvalidSums);
            };
            if hash.len() != 64 || !hash.chars().all(|ch| ch.is_ascii_hexdigit()) {
                return Err(UpdateError::InvalidSums);
            }
            let file_name = name.trim_start_matches('*');
            map.insert(file_name.to_string(), hash.to_ascii_lowercase());
        }
        if map.is_empty() {
            return Err(UpdateError::InvalidSums);
        }
        Ok(map)
    }

    pub fn checksums_match(expected: &str, actual: &str) -> bool {
        expected.eq_ignore_ascii_case(actual) && expected.len() == 64
    }

    pub fn sha256_hex(data: &[u8]) -> String {
        let digest = sha256(data);
        let mut out = String::with_capacity(64);
        for byte in digest {
            out.push_str(&format!("{byte:02x}"));
        }
        out
    }

    pub fn parse_semver(value: &str) -> Option<(u64, u64, u64)> {
        let normalized = normalize_version(value);
        let mut parts = normalized.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next()?.parse().ok()?;
        let patch = parts.next()?;
        if parts.next().is_some()
            || patch.is_empty()
            || !patch.chars().all(|ch| ch.is_ascii_digit())
        {
            return None;
        }
        Some((major, minor, patch.parse().ok()?))
    }

    pub fn plist_string_value(plist: &str, key: &str) -> Option<String> {
        let needle = format!("<key>{key}</key>");
        let mut search = plist;
        while let Some(index) = search.find(&needle) {
            let rest = search[index + needle.len()..].trim_start();
            if let Some(after) = rest.strip_prefix("<string>") {
                let end = after.find("</string>")?;
                return Some(after[..end].to_string());
            }
            search = &search[index + needle.len()..];
        }
        None
    }

    pub fn validate_unpacked_bundle(
        plist: &str,
        expected_version: &str,
        current_version: &str,
    ) -> Result<(), String> {
        let bundle_id = Self::plist_string_value(plist, "CFBundleIdentifier")
            .ok_or_else(|| "The update Info.plist is missing CFBundleIdentifier".to_string())?;
        if bundle_id != Self::BUNDLE_IDENTIFIER {
            return Err(format!(
                "The update CFBundleIdentifier is {bundle_id}, expected {}",
                Self::BUNDLE_IDENTIFIER
            ));
        }
        let version_text = Self::plist_string_value(plist, "CFBundleShortVersionString")
            .ok_or_else(|| {
                "The update Info.plist is missing CFBundleShortVersionString".to_string()
            })?;
        let Some(version) = Self::parse_semver(&version_text) else {
            return Err(format!(
                "The update CFBundleShortVersionString {version_text} is not valid semver"
            ));
        };
        let matches_expected = Self::parse_semver(expected_version) == Some(version);
        let newer_than_running = Self::parse_semver(current_version)
            .map(|current| version > current)
            .unwrap_or(false);
        if matches_expected || newer_than_running {
            Ok(())
        } else {
            Err(format!(
                "The update version {version_text} does not match {expected_version} and is not newer than {current_version}"
            ))
        }
    }

    pub fn bundle_backup_path(destination: &Path) -> PathBuf {
        destination.with_extension("app.old")
    }

    pub fn replace_bundle_with<F>(source: &Path, destination: &Path, copy: F) -> Result<(), String>
    where
        F: FnOnce(&Path, &Path) -> Result<(), String>,
    {
        let backup = Self::bundle_backup_path(destination);
        remove_path(&backup);
        let had_destination = destination.exists();
        if had_destination {
            fs::rename(destination, &backup).map_err(|error| error.to_string())?;
        }
        match copy(source, destination) {
            Ok(()) => {
                remove_path(&backup);
                Ok(())
            }
            Err(error) => {
                remove_path(destination);
                if had_destination && backup.exists() {
                    if let Err(restore_error) = fs::rename(&backup, destination) {
                        return Err(format!(
                            "{error}; also failed to restore the previous OpenPad.app: {restore_error}"
                        ));
                    }
                }
                Err(error)
            }
        }
    }

    pub fn relaunch_helper_script() -> String {
        format!(
            "pid=\"$1\"; app=\"$2\"; i=0; while kill -0 \"$pid\" 2>/dev/null; do i=$((i+1)); if [ \"$i\" -ge {} ]; then break; fi; sleep 0.1; done; /usr/bin/open -n \"$app\"",
            Self::RELAUNCH_HELPER_TIMEOUT_TICKS
        )
    }

    pub fn relaunch_helper_command(pid: u32, bundle_path: &str) -> (String, Vec<String>) {
        (
            "/bin/sh".into(),
            vec![
                "-c".into(),
                Self::relaunch_helper_script(),
                "_".into(),
                pid.to_string(),
                bundle_path.into(),
            ],
        )
    }

    pub fn should_prompt_for_update(
        current: &str,
        latest: &str,
        skipped_version: Option<&str>,
        deferred_version: Option<&str>,
        manual: bool,
    ) -> bool {
        if !Self::is_newer(current, latest) {
            return false;
        }
        if manual {
            return true;
        }
        let latest = normalize_version(latest);
        if skipped_version.map(normalize_version).as_deref() == Some(latest.as_str()) {
            return false;
        }
        if deferred_version.map(normalize_version).as_deref() == Some(latest.as_str()) {
            return false;
        }
        true
    }
}

fn remove_path(path: &Path) {
    if path.is_dir() {
        let _ = fs::remove_dir_all(path);
    } else if path.exists() {
        let _ = fs::remove_file(path);
    }
}

fn asset_url(assets: &[GithubAsset], name: &str) -> Option<String> {
    assets
        .iter()
        .find(|asset| asset.name == name)
        .map(|asset| asset.browser_download_url.clone())
}

fn normalize_version(tag: &str) -> String {
    tag.trim().trim_start_matches('v').to_string()
}

fn version_tuple(value: &str) -> (u64, u64, u64) {
    let normalized = normalize_version(value);
    let mut parts = normalized.split('.');
    let major = parts.next().and_then(|part| part.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|part| part.parse().ok()).unwrap_or(0);
    let patch = parts
        .next()
        .and_then(|part| {
            part.chars()
                .take_while(|ch| ch.is_ascii_digit())
                .collect::<String>()
                .parse()
                .ok()
        })
        .unwrap_or(0);
    (major, minor, patch)
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: Option<String>,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

fn sha256(data: &[u8]) -> [u8; 32] {
    let mut state = [
        0x6a09e667u32,
        0xbb67ae85,
        0x3c6ef372,
        0xa54ff53a,
        0x510e527f,
        0x9b05688c,
        0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).saturating_mul(8);
    let mut buffer = data.to_vec();
    buffer.push(0x80);
    while (buffer.len() % 64) != 56 {
        buffer.push(0);
    }
    buffer.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in buffer.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (index, word) in w.iter_mut().take(16).enumerate() {
            let start = index * 4;
            *word = u32::from_be_bytes(chunk[start..start + 4].try_into().unwrap());
        }
        for index in 16..64 {
            let s0 = w[index - 15].rotate_right(7)
                ^ w[index - 15].rotate_right(18)
                ^ (w[index - 15] >> 3);
            let s1 = w[index - 2].rotate_right(17)
                ^ w[index - 2].rotate_right(19)
                ^ (w[index - 2] >> 10);
            w[index] = w[index - 16]
                .wrapping_add(s0)
                .wrapping_add(w[index - 7])
                .wrapping_add(s1);
        }

        let mut a = state[0];
        let mut b = state[1];
        let mut c = state[2];
        let mut d = state[3];
        let mut e = state[4];
        let mut f = state[5];
        let mut g = state[6];
        let mut h = state[7];

        for index in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[index])
                .wrapping_add(w[index]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }

    let mut out = [0u8; 32];
    for (index, word) in state.iter().enumerate() {
        out[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

# OpenPad

**Hold a key. Your Mac trackpad becomes a 4-zone control pad. Let go, and it is a trackpad again.**

[![Rust](https://img.shields.io/badge/Rust-1.85%2B-DEA584?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![macOS](https://img.shields.io/badge/macOS-14%2B-000000?logo=apple&logoColor=white)](https://www.apple.com/macos)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![CI](https://github.com/3xecutablefile/Openpad/actions/workflows/ci.yml/badge.svg)](https://github.com/3xecutablefile/Openpad/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/3xecutablefile/Openpad?display_name=tag)](https://github.com/3xecutablefile/Openpad/releases/latest)

<p align="center">
  <img src="docs/openpad-zones.svg" alt="OpenPad trackpad zones: left brightness slider, right volume slider, one centered top Play/Pause button, middle draw pad, and optional bottom slider while Right Option is held" width="880">
</p>

OpenPad is a native, MIT-licensed macOS app written in Rust. It stays event-driven on `CFRunLoop`: no polling timers, no SwiftUI, no WebView. Hold **Right Option** (configurable) and a MacBook trackpad or Magic Trackpad turns into sliders, buttons, and a draw pad. Two-finger gestures always pass through to macOS.

## Download

Non-developers can install a real `.dmg` in one click:

1. Download the latest build from **[GitHub Releases](https://github.com/3xecutablefile/Openpad/releases/latest)**.
2. Open `OpenPad.dmg` and drag **OpenPad** to **Applications**.
3. If macOS blocks the first launch of this ad-hoc signed open-source app, run:

```bash
xattr -cr /Applications/OpenPad.app
```

4. Open OpenPad from Applications. The menu bar extra stays available; choose **Open OpenPad…** to open the settings window.

Requires macOS 14+ and a built-in or Magic Trackpad.

## Performance

- **Idle:** 0% CPU target. Modifier and pointer events pass through the HID event tap with no allocation. Raw trackpad frames are ignored until the pad is engaged.
- **HUD:** The overlay is ordered out and unrendered while the pad is inactive.
- **Settings:** The AppKit window is built only when you open it from the menu bar.
- **Release binary:** `opt-level = "z"`, LTO, one codegen unit, stripped, `panic = "abort"`.

## The 4-zone pad

| Zone | What it does |
| --- | --- |
| **Left edge** | Continuous slider with haptic ticks. Default: display brightness. |
| **Right edge** | Continuous slider with haptic ticks. Default: volume. |
| **Bottom edge** | Optional third slider. Off in the Everyday layout. |
| **Top button bar** | 1–8 tap buttons. Default: one centered Play/Pause button. Rows of 3 or fewer can use custom widths. |
| **Middle draw pad** | One-stroke shapes via a [$1 Unistroke Recognizer](https://depts.washington.edu/acelab/proj/dollar/). Circle → Mission Control, Checkmark → Notes, Z → Undo, Swipe Up → New Tab. Unrecognized strokes do nothing. |

Any zone can be disabled. A disabled zone behaves like a normal trackpad.

Slider bindings: Volume, Display Brightness, Keyboard Brightness, Scroll, Zoom, Switch Apps, Switch Tabs, Switch Desktops, Undo/Redo, Media Scrub, or a custom Up/Down action pair.

## 21 presets

Everyday, Media, Browsing, Writing, Screenshots, Presenter, Mac Controls, Minimal, plus app layouts for Safari, Chrome, VS Code, Cursor, Xcode, Terminal, Finder, Notes, Music, Spotify, Figma, Slack, and Notion.

OpenPad watches the frontmost app and switches layouts automatically, falling back to Default. Layouts import and export as JSON.

## Build from source

Requires macOS 14+, a built-in or Magic Trackpad, and Rust 1.85+.

```bash
git clone https://github.com/3xecutablefile/Openpad.git
cd Openpad
cargo test
bash scripts/bundle-app.sh
open dist/OpenPad.app
```

`scripts/bundle-app.sh` builds a release `OpenPad.app` with `Info.plist`, an app icon, and an ad-hoc signature. Move it to `/Applications`.

```bash
MAKE_DMG=1 bash scripts/bundle-app.sh
SIGN_IDENTITY="Apple Development: Your Name (TEAMID)" bash scripts/bundle-app.sh
```

Ad-hoc signatures change on every rebuild, so macOS may treat a rebuilt app as new and ask for permission again.

## Permissions (macOS 14–27.3+)

Raw trackpad coordinates do not need Accessibility. Freezing the pointer, hiding clicks, and sending keyboard shortcuts do.

| macOS | Enable OpenPad in |
| --- | --- |
| **14–26** | System Settings → Privacy & Security → **Accessibility** |
| **27.0–27.2** | System Settings → **Device Control and Data Access** |
| **27.3+** | System Settings → Privacy & Security → **System & App Protection Override** |

1. Launch OpenPad.
2. Allow the prompt, or open Settings → Overview → **Request Permission**.
3. Turn OpenPad on in the pane for your macOS version.
4. After an ad-hoc rebuild, remove the old entry and add `OpenPad.app` again.

The event tap starts as soon as permission is granted. You do not need to relaunch OpenPad.

Without that permission, volume, brightness, playback, Mission Control, and opening apps or Shortcuts can still work. Copy, tabs, scroll, zoom, typed text, and pointer freeze need it.

## GUI app

Choose **Open OpenPad…** in the menu bar to open a native AppKit window:

- **Overview** — Enabled/Paused, Accessibility status, event-tap status, and Test buttons.
- **Zones & Actions** — enable zones, bind sliders, and edit the top button (shortcuts, apps, URLs, media, shell).
- **Presets** — starter profiles, the full layout catalog, and custom presets.
- **Shapes / Layouts & Apps** — built-in shapes and per-app layout rules.
- **Trigger & Appearance** — hold vs toggle, freeze cursor while active, haptics, HUD, Launch at Login, Dock vs menu-bar-only.
- **Backup & Diagnostics** — export/import JSON, reset, in-memory activity log, permission, and event-tap status.

## Use it

1. Hold the trigger key (Right Option by default).
2. Slide the left edge for brightness and the right edge for volume.
3. Tap the centered top Play/Pause button, or slide across a multi-button row and lift.
4. Draw a circle, check, Z, or upward swipe in the middle.
5. Release the key, or press Escape to cancel immediately.

If you run out of trackpad while sliding, lift and put your finger back down: OpenPad keeps the previous slider position and continues from there until you release the pad.

While the pad is active, **Freeze Cursor While Active** (on by default) keeps the pointer still and ignores clicks so nothing behind OpenPad is pressed. The event tap prefers `.cghidEventTap` and falls back to `.cgSessionEventTap`. The HUD shows a live finger dot, the hovered zone or button, and the action that will fire when you lift.

Other trigger keys: Left Option, Right/Left Command, Control, Left/Right Control, Fn/Globe, Left/Right Shift.

## Architecture

```
src/                 Testable engine: zones, sliders, $1 recognizer, presets, JSON
src/macos/           AppKit runtime: MultitouchSupport, CGEventTap, HUD, menu bar, settings
```

The core crate never talks to hardware. Tests drive `PadEngine` with recorded frames.

Raw contacts come from Apple's private `MultitouchSupport.framework` via `dlopen` / `dlsym`, the usual open-source path for normalized `(0…1, 0…1)` coordinates. A macOS update can change that framework. The App Store does not allow it.

Settings live in `~/Library/Application Support/OpenPad/settings.json`. Touches are used as they arrive and are not stored.

## Privacy

No network code. OpenPad watches modifier keys and trackpad contacts, not typed text. Layouts, shapes, and settings stay on the Mac unless you export JSON yourself.

## License

MIT. See [LICENSE](LICENSE).

The $1 Unistroke Recognizer is from Wobbrock, Wilson, and Li (UIST 2007). This repo contains an independent implementation of that published algorithm.

OpenPad is an independent open-source project.

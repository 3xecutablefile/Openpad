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

OpenPad is a native, MIT-licensed macOS app written in Rust. It is part of the modular **OpenSuite** ecosystem alongside [Ghostbar Superbuffed](https://github.com/3xecutablefile/ghostbar-superbuffed). It stays event-driven on `CFRunLoop`: no SwiftUI, no WebView. Hold **Right Option** (configurable) and a MacBook trackpad or Magic Trackpad turns into sliders, buttons, and a draw pad. Two-finger gestures always pass through to macOS.

Optional **Edge & Corner Gestures** can stay on while the pad is idle: slide an outer edge for volume, brightness, keyboard light, or media, and double-tap a corner for a shortcut. Those gestures stay quiet while the hold-to-pad mode is active.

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

- **Idle:** 0% CPU target. Modifier and pointer events pass through the HID event tap with no allocation. Raw trackpad frames are ignored until the pad is engaged, unless optional Edge & Corner Gestures are enabled.
- **HUD:** The overlay is ordered out and unrendered while the pad is inactive. Volume and brightness use a compact right-edge pill that stays hidden at launch and while idle, appears only while those controls are in use, and fades out shortly after adjustments stop.
- **Settings:** The AppKit window is built only when you open it from the menu bar.
- **Updates:** OpenPad checks the latest GitHub Release once at launch, from **Check for Updates…**, and on a six-hour `NSTimer`. There is no idle polling loop.
- **Release binary:** `opt-level = "z"`, LTO, one codegen unit, stripped, `panic = "unwind"`.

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

**Scroll** is unbounded. Sliding an edge sends continuous pixel scroll-wheel events with no 0–1 ceiling. Hold near the end of the edge, or anywhere away from the center, and OpenPad keeps scrolling like a joystick until you lift or leave the edge. Invert and sensitivity still apply.

## Edge & Corner Gestures

This mode is off until you enable it from the menu bar or **Open OpenPad… → Trackpad**.

| Gesture | Default |
| --- | --- |
| Slide the **right** edge | System volume |
| Slide the **left** edge | Display brightness |
| Slide the **top** edge | Keyboard backlight |
| Slide the **bottom** edge | Media scrub (left/right arrow fallback) |
| Double-tap **top-left** | Mission Control |
| Double-tap **top-right** | Mute |
| Double-tap **bottom-left** | Lock Screen |
| Double-tap **bottom-right** | Spotlight |

A tap or click that starts on an edge still behaves like a normal trackpad. Only a slide that begins in the thin edge strip captures the pointer. Edge width, sensitivity, edge slider bindings, and corner actions are configurable from the Trackpad pane and apply immediately. While Right Option (or the chosen trigger) is held, OpenPad uses the 4-zone pad and ignores these always-on gestures.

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
2. Allow the prompt, or open OpenPad → Draw → **Open Settings** on the permission pill.
3. Turn OpenPad on in the pane for your macOS version.
4. After an ad-hoc rebuild, remove the old entry and add `OpenPad.app` again.

The event tap starts as soon as permission is granted. You do not need to relaunch OpenPad.

Without that permission, volume, brightness, playback, Mission Control, and opening apps or Shortcuts can still work. Copy, tabs, scroll, zoom, typed text, and pointer freeze need it.

## GUI app

Choose **Open OpenPad…** in the menu bar to open a native AppKit window with a translucent titlebar and three panes:

- **Draw** — Active/Idle/Paused status, pause/resume, Accessibility permission pill, freeze cursor, continuous clutching, trigger key, hold vs toggle, haptics, HUD, hold-to-pad zones, the centered top button, presets, and shapes.
- **Trackpad** — an interactive landscape trackpad diagram for the four edge sliders and four corner double-taps, plus edge width, sensitivity, always-on edge bindings, and hold-to-pad slider bindings.
- **Settings** — Launch at Login, Dock vs menu-bar-only, shared OpenSuite config path (`~/.config/opensuite/config.json`), version, **Check for Updates**, export/import JSON, reset, permission help, and the activity log.

## Use it

1. Hold the trigger key (Right Option by default).
2. Slide the left edge for brightness and the right edge for volume.
3. Tap the centered top Play/Pause button, or slide across a multi-button row and lift.
4. Draw a circle, check, Z, or upward swipe in the middle.
5. Release the key, or press Escape to cancel immediately.

If you run out of trackpad while sliding a level control such as volume or brightness, lift and put your finger back down: OpenPad keeps the previous slider position and continues from there until you release the pad. Scroll does not use that continuation ceiling: keep the finger down and it keeps scrolling.

While the pad is active, **Freeze Cursor While Active** (on by default) keeps the pointer still and ignores clicks so nothing behind OpenPad is pressed. The event tap prefers `.cghidEventTap` and falls back to `.cgSessionEventTap`. The HUD shows a live finger dot, the hovered zone or button, and the action that will fire when you lift. Volume and brightness adjustments also show a small vertical pill on the right edge of the active screen.

Other trigger keys: Left Option, Right/Left Command, Control, Left/Right Control, Fn/Globe, Left/Right Shift.

## Architecture

```
src/                 Testable engine: zones, sliders, $1 recognizer, presets, JSON
src/macos/           AppKit runtime: MultitouchSupport, CGEventTap, HUD, menu bar, settings
```

The core crate never talks to hardware. Tests drive `PadEngine` with recorded frames.

Raw contacts come from Apple's private `MultitouchSupport.framework` via `dlopen` / `dlsym`, the usual open-source path for normalized `(0…1, 0…1)` coordinates. A macOS update can change that framework. The App Store does not allow it.

Settings live in `~/Library/Application Support/OpenPad/settings.json`. If `~/.config/opensuite/config.json` exists, OpenPad overlays the shared OpenSuite keys and otherwise keeps its local settings. Touches are used as they arrive and are not stored.

Every push to `main` publishes a GitHub Release with `OpenPad.app.zip`, `OpenPad.dmg`, and `SHA256SUMS.txt`. The in-app updater downloads those assets, checks the zip against `SHA256SUMS.txt`, and replaces the installed app.

## Privacy

OpenPad watches modifier keys and trackpad contacts, not typed text. Layouts, shapes, and settings stay on the Mac unless you export JSON yourself. Update checks contact GitHub Releases for `3xecutablefile/Openpad` and do not send trackpad data.

## License

MIT. See [LICENSE](LICENSE).

The $1 Unistroke Recognizer is from Wobbrock, Wilson, and Li (UIST 2007). This repo contains an independent implementation of that published algorithm.

OpenPad is part of the modular OpenSuite ecosystem from [3xecutablefile](https://github.com/3xecutablefile), alongside [Ghostbar Superbuffed](https://github.com/3xecutablefile/ghostbar-superbuffed).

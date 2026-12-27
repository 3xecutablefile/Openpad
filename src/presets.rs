use crate::action::PadAction;
use crate::binding::SliderBinding;
use crate::button_row::PadButton;
use crate::layout::{AppLayoutRule, AppSettings, PadLayout, SliderSlot};
use crate::zone::ZoneEnablement;

#[derive(Clone, Debug)]
pub struct LayoutPreset {
    pub id: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    pub bundle_identifier: Option<&'static str>,
}

impl LayoutPreset {
    pub fn make_layout(&self) -> PadLayout {
        match self.id {
            "everyday" | "starter-productivity" => everyday_layout(),
            "media" | "starter-media" => media_layout(),
            "browsing" => browsing_layout(),
            "writing" => writing_layout(),
            "screenshots" => screenshots_layout(),
            "presenter" => presenter_layout(),
            "mac-controls" | "starter-windows" => mac_controls_layout(),
            "minimal" => minimal_layout(),
            "safari" => app_layout(
                "Safari",
                "safari",
                SliderBinding::SwitchTabs,
                SliderBinding::Zoom,
                vec![PadButton::new("Reload", PadAction::Reload).with_symbol("arrow.clockwise")],
            ),
            "chrome" => app_layout(
                "Chrome",
                "chrome",
                SliderBinding::SwitchTabs,
                SliderBinding::Zoom,
                vec![PadButton::new("Reload", PadAction::Reload).with_symbol("arrow.clockwise")],
            ),
            "vscode" | "starter-developer" => app_layout(
                "VS Code",
                "vscode",
                SliderBinding::UndoRedo,
                SliderBinding::Scroll,
                vec![PadButton::new(
                    "Save",
                    PadAction::KeyboardShortcut {
                        key_code: 1,
                        modifiers: crate::action::ShortcutModifiers::COMMAND,
                    },
                )
                .with_symbol("square.and.arrow.down")],
            ),
            "cursor" => app_layout(
                "Cursor",
                "cursor",
                SliderBinding::UndoRedo,
                SliderBinding::Scroll,
                vec![PadButton::new(
                    "Save",
                    PadAction::KeyboardShortcut {
                        key_code: 1,
                        modifiers: crate::action::ShortcutModifiers::COMMAND,
                    },
                )
                .with_symbol("square.and.arrow.down")],
            ),
            "xcode" => app_layout(
                "Xcode",
                "xcode",
                SliderBinding::UndoRedo,
                SliderBinding::Scroll,
                vec![PadButton::new(
                    "Run",
                    PadAction::KeyboardShortcut {
                        key_code: 15,
                        modifiers: crate::action::ShortcutModifiers::COMMAND,
                    },
                )
                .with_symbol("play.fill")],
            ),
            "terminal" => app_layout(
                "Terminal",
                "terminal",
                SliderBinding::Scroll,
                SliderBinding::Zoom,
                vec![PadButton::new("New", PadAction::NewTab).with_symbol("plus")],
            ),
            "finder" => app_layout(
                "Finder",
                "finder",
                SliderBinding::Scroll,
                SliderBinding::Zoom,
                vec![PadButton::new(
                    "New Folder",
                    PadAction::KeyboardShortcut {
                        key_code: 45,
                        modifiers: crate::action::ShortcutModifiers::COMMAND
                            .union(crate::action::ShortcutModifiers::SHIFT),
                    },
                )
                .with_symbol("folder.badge.plus")],
            ),
            "notes" => app_layout(
                "Notes",
                "notes",
                SliderBinding::UndoRedo,
                SliderBinding::Scroll,
                vec![PadButton::new(
                    "New",
                    PadAction::KeyboardShortcut {
                        key_code: 45,
                        modifiers: crate::action::ShortcutModifiers::COMMAND,
                    },
                )
                .with_symbol("square.and.pencil")],
            ),
            "music" => app_layout(
                "Music",
                "music",
                SliderBinding::MediaScrub,
                SliderBinding::Volume,
                PadLayout::default_buttons(),
            ),
            "spotify" => app_layout(
                "Spotify",
                "spotify",
                SliderBinding::MediaScrub,
                SliderBinding::Volume,
                PadLayout::default_buttons(),
            ),
            "figma" => app_layout(
                "Figma",
                "figma",
                SliderBinding::UndoRedo,
                SliderBinding::Zoom,
                vec![PadButton::new(
                    "Zoom Fit",
                    PadAction::KeyboardShortcut {
                        key_code: 29,
                        modifiers: crate::action::ShortcutModifiers::SHIFT,
                    },
                )
                .with_symbol("arrow.up.left.and.arrow.down.right")],
            ),
            "slack" => app_layout(
                "Slack",
                "slack",
                SliderBinding::SwitchTabs,
                SliderBinding::Scroll,
                vec![PadButton::new(
                    "Jump",
                    PadAction::KeyboardShortcut {
                        key_code: 40,
                        modifiers: crate::action::ShortcutModifiers::COMMAND,
                    },
                )
                .with_symbol("magnifyingglass")],
            ),
            "notion" => app_layout(
                "Notion",
                "notion",
                SliderBinding::UndoRedo,
                SliderBinding::Scroll,
                vec![PadButton::new(
                    "Search",
                    PadAction::KeyboardShortcut {
                        key_code: 35,
                        modifiers: crate::action::ShortcutModifiers::COMMAND,
                    },
                )
                .with_symbol("magnifyingglass")],
            ),
            _ => everyday_layout(),
        }
    }
}

pub struct PresetCatalog;

impl PresetCatalog {
    pub const ALL: [LayoutPreset; 21] = [
        LayoutPreset {
            id: "everyday",
            name: "Everyday",
            summary: "Brightness, volume, a centered Play/Pause button, and the default shapes.",
            bundle_identifier: None,
        },
        LayoutPreset {
            id: "media",
            name: "Media",
            summary: "Scrub, volume, and playback controls.",
            bundle_identifier: None,
        },
        LayoutPreset {
            id: "browsing",
            name: "Browsing",
            summary: "Tabs, history, zoom, and reload.",
            bundle_identifier: None,
        },
        LayoutPreset {
            id: "writing",
            name: "Writing",
            summary: "Undo, copy/paste, and document navigation.",
            bundle_identifier: None,
        },
        LayoutPreset {
            id: "screenshots",
            name: "Screenshots",
            summary: "Capture, lock, and display tools.",
            bundle_identifier: None,
        },
        LayoutPreset {
            id: "presenter",
            name: "Presenter",
            summary: "Advance slides and keep the display awake-adjacent controls handy.",
            bundle_identifier: None,
        },
        LayoutPreset {
            id: "mac-controls",
            name: "Mac Controls",
            summary: "System brightness, volume, Mission Control, and Spotlight.",
            bundle_identifier: None,
        },
        LayoutPreset {
            id: "minimal",
            name: "Minimal",
            summary: "Volume on the right edge only. Everything else stays a trackpad.",
            bundle_identifier: None,
        },
        LayoutPreset {
            id: "safari",
            name: "Safari",
            summary: "Layout tuned for Safari.",
            bundle_identifier: Some("com.apple.Safari"),
        },
        LayoutPreset {
            id: "chrome",
            name: "Chrome",
            summary: "Layout tuned for Chrome.",
            bundle_identifier: Some("com.google.Chrome"),
        },
        LayoutPreset {
            id: "vscode",
            name: "VS Code",
            summary: "Layout tuned for VS Code.",
            bundle_identifier: Some("com.microsoft.VSCode"),
        },
        LayoutPreset {
            id: "cursor",
            name: "Cursor",
            summary: "Layout tuned for Cursor.",
            bundle_identifier: Some("com.todesktop.230313mzl4w4u92"),
        },
        LayoutPreset {
            id: "xcode",
            name: "Xcode",
            summary: "Layout tuned for Xcode.",
            bundle_identifier: Some("com.apple.dt.Xcode"),
        },
        LayoutPreset {
            id: "terminal",
            name: "Terminal",
            summary: "Layout tuned for Terminal.",
            bundle_identifier: Some("com.apple.Terminal"),
        },
        LayoutPreset {
            id: "finder",
            name: "Finder",
            summary: "Layout tuned for Finder.",
            bundle_identifier: Some("com.apple.finder"),
        },
        LayoutPreset {
            id: "notes",
            name: "Notes",
            summary: "Layout tuned for Notes.",
            bundle_identifier: Some("com.apple.Notes"),
        },
        LayoutPreset {
            id: "music",
            name: "Music",
            summary: "Layout tuned for Music.",
            bundle_identifier: Some("com.apple.Music"),
        },
        LayoutPreset {
            id: "spotify",
            name: "Spotify",
            summary: "Layout tuned for Spotify.",
            bundle_identifier: Some("com.spotify.client"),
        },
        LayoutPreset {
            id: "figma",
            name: "Figma",
            summary: "Layout tuned for Figma.",
            bundle_identifier: Some("com.figma.Desktop"),
        },
        LayoutPreset {
            id: "slack",
            name: "Slack",
            summary: "Layout tuned for Slack.",
            bundle_identifier: Some("com.tinyspeck.slackmacgap"),
        },
        LayoutPreset {
            id: "notion",
            name: "Notion",
            summary: "Layout tuned for Notion.",
            bundle_identifier: Some("notion.id"),
        },
    ];

    pub const STARTER: [LayoutPreset; 4] = [
        LayoutPreset {
            id: "starter-productivity",
            name: "Default / Productivity",
            summary: "Everyday brightness, volume, a centered Play/Pause button, and shapes.",
            bundle_identifier: None,
        },
        LayoutPreset {
            id: "starter-media",
            name: "Media & Audio",
            summary: "Playback, scrub, and volume.",
            bundle_identifier: None,
        },
        LayoutPreset {
            id: "starter-developer",
            name: "Developer",
            summary: "Undo, scroll, save, and terminal-friendly shortcuts.",
            bundle_identifier: None,
        },
        LayoutPreset {
            id: "starter-windows",
            name: "Window & Spaces",
            summary: "Mission Control, Spotlight, Desktop, and lock.",
            bundle_identifier: None,
        },
    ];

    pub fn preset(id: &str) -> Option<&'static LayoutPreset> {
        Self::ALL
            .iter()
            .chain(Self::STARTER.iter())
            .find(|preset| preset.id == id)
    }

    pub fn layout(id: &str) -> Option<PadLayout> {
        Self::preset(id).map(LayoutPreset::make_layout)
    }

    pub fn popup_titles(settings: &AppSettings) -> Vec<String> {
        let mut titles: Vec<String> = Self::STARTER
            .iter()
            .chain(Self::ALL.iter())
            .map(|preset| preset.name.to_string())
            .collect();
        titles.extend(
            settings
                .custom_presets
                .iter()
                .map(|preset| preset.name.clone()),
        );
        titles
    }

    pub fn factory_settings() -> AppSettings {
        let everyday = everyday_layout();
        let mut layouts = vec![everyday.clone()];
        let mut rules = Vec::new();
        for preset in Self::ALL.iter().filter(|preset| preset.id != "everyday") {
            let layout = preset.make_layout();
            if let Some(bundle) = preset.bundle_identifier {
                rules.push(AppLayoutRule::new(bundle, preset.name, layout.id));
            }
            layouts.push(layout);
        }
        AppSettings::new(everyday.id, layouts, rules)
    }
}

fn everyday_layout() -> PadLayout {
    let mut layout = PadLayout::new("Everyday");
    layout.preset_identifier = Some("everyday".into());
    layout.left_slider = SliderSlot::new(SliderBinding::DisplayBrightness);
    layout.right_slider = SliderSlot::new(SliderBinding::Volume);
    layout.buttons = PadLayout::default_buttons();
    layout
}

fn media_layout() -> PadLayout {
    let mut layout = PadLayout::new("Media");
    layout.preset_identifier = Some("media".into());
    layout.zones = ZoneEnablement {
        bottom_edge: true,
        ..ZoneEnablement::default()
    };
    layout.left_slider = SliderSlot::new(SliderBinding::MediaScrub);
    layout.right_slider = SliderSlot::new(SliderBinding::Volume);
    layout.bottom_slider = SliderSlot::new(SliderBinding::SwitchTabs);
    layout.buttons = PadLayout::default_buttons();
    layout
}

fn browsing_layout() -> PadLayout {
    let mut layout = PadLayout::new("Browsing");
    layout.preset_identifier = Some("browsing".into());
    layout.left_slider = SliderSlot::new(SliderBinding::SwitchTabs);
    layout.right_slider = SliderSlot::new(SliderBinding::Zoom);
    layout.buttons =
        vec![PadButton::new("Reload", PadAction::Reload).with_symbol("arrow.clockwise")];
    layout
}

fn writing_layout() -> PadLayout {
    let mut layout = PadLayout::new("Writing");
    layout.preset_identifier = Some("writing".into());
    layout.left_slider = SliderSlot::new(SliderBinding::UndoRedo);
    layout.right_slider = SliderSlot::new(SliderBinding::Scroll);
    layout.buttons = vec![PadButton::new(
        "Save",
        PadAction::KeyboardShortcut {
            key_code: 1,
            modifiers: crate::action::ShortcutModifiers::COMMAND,
        },
    )
    .with_symbol("square.and.arrow.down")];
    layout
}

fn screenshots_layout() -> PadLayout {
    let mut layout = PadLayout::new("Screenshots");
    layout.preset_identifier = Some("screenshots".into());
    layout.buttons = vec![PadButton::new("Shot", PadAction::Screenshot).with_symbol("camera")];
    layout
}

fn presenter_layout() -> PadLayout {
    let mut layout = PadLayout::new("Presenter");
    layout.preset_identifier = Some("presenter".into());
    layout.left_slider = SliderSlot::new(SliderBinding::Custom {
        up: PadAction::KeyboardShortcut {
            key_code: 126,
            modifiers: crate::action::ShortcutModifiers::empty(),
        },
        down: PadAction::KeyboardShortcut {
            key_code: 125,
            modifiers: crate::action::ShortcutModifiers::empty(),
        },
    });
    layout.right_slider = SliderSlot::new(SliderBinding::Volume);
    layout.buttons = vec![PadButton::new(
        "Next",
        PadAction::KeyboardShortcut {
            key_code: 124,
            modifiers: crate::action::ShortcutModifiers::empty(),
        },
    )
    .with_symbol("arrow.right")];
    layout
}

fn mac_controls_layout() -> PadLayout {
    let mut layout = PadLayout::new("Mac Controls");
    layout.preset_identifier = Some("mac-controls".into());
    layout.zones = ZoneEnablement {
        bottom_edge: true,
        ..ZoneEnablement::default()
    };
    layout.left_slider = SliderSlot::new(SliderBinding::DisplayBrightness);
    layout.right_slider = SliderSlot::new(SliderBinding::Volume);
    layout.bottom_slider = SliderSlot::new(SliderBinding::KeyboardBrightness);
    layout.buttons =
        vec![PadButton::new("Mission", PadAction::MissionControl).with_symbol("rectangle.3.group")];
    layout
}

fn minimal_layout() -> PadLayout {
    let mut layout = PadLayout::new("Minimal");
    layout.preset_identifier = Some("minimal".into());
    layout.zones = ZoneEnablement {
        left_edge: false,
        right_edge: true,
        bottom_edge: false,
        top_buttons: false,
        middle_draw: false,
    };
    layout.left_slider = SliderSlot::new(SliderBinding::None);
    layout.right_slider = SliderSlot::new(SliderBinding::Volume);
    layout.buttons = Vec::new();
    layout
}

fn app_layout(
    name: &str,
    id: &str,
    left: SliderBinding,
    right: SliderBinding,
    buttons: Vec<PadButton>,
) -> PadLayout {
    let mut layout = PadLayout::new(name);
    layout.preset_identifier = Some(id.into());
    layout.left_slider = SliderSlot::new(left);
    layout.right_slider = SliderSlot::new(right);
    layout.buttons = buttons;
    layout
}

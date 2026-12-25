import Foundation

public struct LayoutPreset: Hashable, Sendable, Identifiable {
    public var id: String
    public var name: String
    public var summary: String
    public var bundleIdentifier: String?
    public var makeLayout: @Sendable () -> PadLayout

    public init(
        id: String,
        name: String,
        summary: String,
        bundleIdentifier: String? = nil,
        makeLayout: @escaping @Sendable () -> PadLayout
    ) {
        self.id = id
        self.name = name
        self.summary = summary
        self.bundleIdentifier = bundleIdentifier
        self.makeLayout = makeLayout
    }

    public static func == (lhs: LayoutPreset, rhs: LayoutPreset) -> Bool {
        lhs.id == rhs.id
    }

    public func hash(into hasher: inout Hasher) {
        hasher.combine(id)
    }
}

public enum PresetCatalog {
    public static let all: [LayoutPreset] = [
        everyday, media, browsing, writing, screenshots, presenter, macControls, minimal,
        safari, chrome, vsCode, cursor, xcode, terminal, finder, notes, music, spotify, figma, slack, notion
    ]

    public static let starter: [LayoutPreset] = [
        LayoutPreset(
            id: "starter-productivity",
            name: "Default / Productivity",
            summary: "Everyday brightness, volume, media buttons, and shapes."
        ) { everyday.makeLayout() },
        LayoutPreset(
            id: "starter-media",
            name: "Media & Audio",
            summary: "Playback, scrub, and volume."
        ) { media.makeLayout() },
        LayoutPreset(
            id: "starter-developer",
            name: "Developer",
            summary: "Undo, scroll, save, and terminal-friendly shortcuts."
        ) { vsCode.makeLayout() },
        LayoutPreset(
            id: "starter-windows",
            name: "Window & Spaces",
            summary: "Mission Control, Spotlight, Desktop, and lock."
        ) { macControls.makeLayout() }
    ]

    public static func preset(id: String) -> LayoutPreset? {
        all.first { $0.id == id }
    }

    public static func layout(id: String) -> PadLayout? {
        preset(id: id)?.makeLayout()
    }

    public static let everyday = LayoutPreset(
        id: "everyday",
        name: "Everyday",
        summary: "Brightness, volume, media buttons, and the default shapes."
    ) {
        PadLayout(
            name: "Everyday",
            presetIdentifier: "everyday",
            leftSlider: SliderSlot(binding: .displayBrightness),
            rightSlider: SliderSlot(binding: .volume),
            buttons: PadLayout.defaultButtons
        )
    }

    public static let media = LayoutPreset(
        id: "media",
        name: "Media",
        summary: "Scrub, volume, and playback controls."
    ) {
        PadLayout(
            name: "Media",
            presetIdentifier: "media",
            zones: ZoneEnablement(bottomEdge: true),
            leftSlider: SliderSlot(binding: .mediaScrub),
            rightSlider: SliderSlot(binding: .volume),
            bottomSlider: SliderSlot(binding: .switchTabs),
            buttons: [
                PadButton(label: "Previous", action: .previousTrack),
                PadButton(label: "Play/Pause", action: .playPause),
                PadButton(label: "Next", action: .nextTrack),
                PadButton(label: "Mute", action: .mute)
            ]
        )
    }

    public static let browsing = LayoutPreset(
        id: "browsing",
        name: "Browsing",
        summary: "Tabs, history, zoom, and reload."
    ) {
        PadLayout(
            name: "Browsing",
            presetIdentifier: "browsing",
            leftSlider: SliderSlot(binding: .switchTabs),
            rightSlider: SliderSlot(binding: .zoom),
            buttons: [
                PadButton(label: "Back", action: .back),
                PadButton(label: "Reload", action: .reload),
                PadButton(label: "Forward", action: .forward),
                PadButton(label: "New Tab", action: .newTab)
            ]
        )
    }

    public static let writing = LayoutPreset(
        id: "writing",
        name: "Writing",
        summary: "Undo, copy/paste, and document navigation."
    ) {
        PadLayout(
            name: "Writing",
            presetIdentifier: "writing",
            leftSlider: SliderSlot(binding: .undoRedo),
            rightSlider: SliderSlot(binding: .scroll),
            buttons: [
                PadButton(label: "Copy", action: .copy),
                PadButton(label: "Paste", action: .paste),
                PadButton(label: "Undo", action: .undo),
                PadButton(label: "Save", action: .keyboardShortcut(keyCode: 1, modifiers: .command))
            ]
        )
    }

    public static let screenshots = LayoutPreset(
        id: "screenshots",
        name: "Screenshots",
        summary: "Capture, lock, and display tools."
    ) {
        PadLayout(
            name: "Screenshots",
            presetIdentifier: "screenshots",
            leftSlider: SliderSlot(binding: .displayBrightness),
            rightSlider: SliderSlot(binding: .volume),
            buttons: [
                PadButton(label: "Shot", action: .screenshot),
                PadButton(label: "Lock", action: .lockScreen),
                PadButton(label: "Sleep", action: .sleepDisplay)
            ]
        )
    }

    public static let presenter = LayoutPreset(
        id: "presenter",
        name: "Presenter",
        summary: "Advance slides and keep the display awake-adjacent controls handy."
    ) {
        PadLayout(
            name: "Presenter",
            presetIdentifier: "presenter",
            leftSlider: SliderSlot(binding: .custom(
                up: .keyboardShortcut(keyCode: 126, modifiers: []),
                down: .keyboardShortcut(keyCode: 125, modifiers: [])
            )),
            rightSlider: SliderSlot(binding: .volume),
            buttons: [
                PadButton(label: "Prev", action: .keyboardShortcut(keyCode: 123, modifiers: [])),
                PadButton(label: "Next", action: .keyboardShortcut(keyCode: 124, modifiers: [])),
                PadButton(label: "Desktop", action: .showDesktop)
            ]
        )
    }

    public static let macControls = LayoutPreset(
        id: "mac-controls",
        name: "Mac Controls",
        summary: "System brightness, volume, Mission Control, and Spotlight."
    ) {
        PadLayout(
            name: "Mac Controls",
            presetIdentifier: "mac-controls",
            zones: ZoneEnablement(bottomEdge: true),
            leftSlider: SliderSlot(binding: .displayBrightness),
            rightSlider: SliderSlot(binding: .volume),
            bottomSlider: SliderSlot(binding: .keyboardBrightness),
            buttons: [
                PadButton(label: "Mission", action: .missionControl),
                PadButton(label: "Spotlight", action: .spotlight),
                PadButton(label: "Desktop", action: .showDesktop),
                PadButton(label: "Lock", action: .lockScreen)
            ]
        )
    }

    public static let minimal = LayoutPreset(
        id: "minimal",
        name: "Minimal",
        summary: "Volume on the right edge only. Everything else stays a trackpad."
    ) {
        PadLayout(
            name: "Minimal",
            presetIdentifier: "minimal",
            zones: ZoneEnablement(leftEdge: false, rightEdge: true, bottomEdge: false, topButtons: false, middleDraw: false),
            leftSlider: SliderSlot(binding: .none),
            rightSlider: SliderSlot(binding: .volume),
            buttons: []
        )
    }

    public static let safari = appPreset(
        id: "safari",
        name: "Safari",
        bundle: "com.apple.Safari",
        left: .switchTabs,
        right: .zoom,
        buttons: [
            PadButton(label: "Back", action: .back),
            PadButton(label: "Reload", action: .reload),
            PadButton(label: "New Tab", action: .newTab)
        ]
    )

    public static let chrome = appPreset(
        id: "chrome",
        name: "Chrome",
        bundle: "com.google.Chrome",
        left: .switchTabs,
        right: .zoom,
        buttons: [
            PadButton(label: "Back", action: .back),
            PadButton(label: "Reload", action: .reload),
            PadButton(label: "New Tab", action: .newTab)
        ]
    )

    public static let vsCode = appPreset(
        id: "vscode",
        name: "VS Code",
        bundle: "com.microsoft.VSCode",
        left: .undoRedo,
        right: .scroll,
        buttons: [
            PadButton(label: "Palette", action: .keyboardShortcut(keyCode: 35, modifiers: [.command, .shift])),
            PadButton(label: "Save", action: .keyboardShortcut(keyCode: 1, modifiers: .command)),
            PadButton(label: "Terminal", action: .keyboardShortcut(keyCode: 50, modifiers: .control))
        ]
    )

    public static let cursor = appPreset(
        id: "cursor",
        name: "Cursor",
        bundle: "com.todesktop.230313mzl4w4u92",
        left: .undoRedo,
        right: .scroll,
        buttons: [
            PadButton(label: "Palette", action: .keyboardShortcut(keyCode: 35, modifiers: [.command, .shift])),
            PadButton(label: "Save", action: .keyboardShortcut(keyCode: 1, modifiers: .command)),
            PadButton(label: "Chat", action: .keyboardShortcut(keyCode: 37, modifiers: .command))
        ]
    )

    public static let xcode = appPreset(
        id: "xcode",
        name: "Xcode",
        bundle: "com.apple.dt.Xcode",
        left: .undoRedo,
        right: .scroll,
        buttons: [
            PadButton(label: "Build", action: .keyboardShortcut(keyCode: 11, modifiers: .command)),
            PadButton(label: "Run", action: .keyboardShortcut(keyCode: 15, modifiers: .command)),
            PadButton(label: "Stop", action: .keyboardShortcut(keyCode: 47, modifiers: .command))
        ]
    )

    public static let terminal = appPreset(
        id: "terminal",
        name: "Terminal",
        bundle: "com.apple.Terminal",
        left: .scroll,
        right: .zoom,
        buttons: [
            PadButton(label: "New", action: .newTab),
            PadButton(label: "Clear", action: .keyboardShortcut(keyCode: 40, modifiers: .command)),
            PadButton(label: "Close", action: .closeTab)
        ]
    )

    public static let finder = appPreset(
        id: "finder",
        name: "Finder",
        bundle: "com.apple.finder",
        left: .scroll,
        right: .zoom,
        buttons: [
            PadButton(label: "Back", action: .back),
            PadButton(label: "Forward", action: .forward),
            PadButton(label: "New Folder", action: .keyboardShortcut(keyCode: 45, modifiers: [.command, .shift]))
        ]
    )

    public static let notes = appPreset(
        id: "notes",
        name: "Notes",
        bundle: "com.apple.Notes",
        left: .undoRedo,
        right: .scroll,
        buttons: [
            PadButton(label: "New", action: .keyboardShortcut(keyCode: 45, modifiers: .command)),
            PadButton(label: "Copy", action: .copy),
            PadButton(label: "Paste", action: .paste)
        ]
    )

    public static let music = appPreset(
        id: "music",
        name: "Music",
        bundle: "com.apple.Music",
        left: .mediaScrub,
        right: .volume,
        buttons: PadLayout.defaultButtons
    )

    public static let spotify = appPreset(
        id: "spotify",
        name: "Spotify",
        bundle: "com.spotify.client",
        left: .mediaScrub,
        right: .volume,
        buttons: PadLayout.defaultButtons
    )

    public static let figma = appPreset(
        id: "figma",
        name: "Figma",
        bundle: "com.figma.Desktop",
        left: .undoRedo,
        right: .zoom,
        buttons: [
            PadButton(label: "Copy", action: .copy),
            PadButton(label: "Paste", action: .paste),
            PadButton(label: "Zoom Fit", action: .keyboardShortcut(keyCode: 29, modifiers: [.shift]))
        ]
    )

    public static let slack = appPreset(
        id: "slack",
        name: "Slack",
        bundle: "com.tinyspeck.slackmacgap",
        left: .switchTabs,
        right: .scroll,
        buttons: [
            PadButton(label: "Jump", action: .keyboardShortcut(keyCode: 40, modifiers: .command)),
            PadButton(label: "Unread", action: .keyboardShortcut(keyCode: 32, modifiers: [.option, .shift])),
            PadButton(label: "New", action: .newTab)
        ]
    )

    public static let notion = appPreset(
        id: "notion",
        name: "Notion",
        bundle: "notion.id",
        left: .undoRedo,
        right: .scroll,
        buttons: [
            PadButton(label: "Search", action: .keyboardShortcut(keyCode: 35, modifiers: .command)),
            PadButton(label: "New", action: .newTab),
            PadButton(label: "Back", action: .back)
        ]
    )

    public static func factorySettings() -> AppSettings {
        let everydayLayout = everyday.makeLayout()
        var layouts = [everydayLayout]
        var rules: [AppLayoutRule] = []
        for preset in all where preset.id != "everyday" {
            let layout = preset.makeLayout()
            layouts.append(layout)
            if let bundle = preset.bundleIdentifier {
                rules.append(AppLayoutRule(bundleIdentifier: bundle, appName: preset.name, layoutID: layout.id))
            }
        }
        return AppSettings(
            defaultLayoutID: everydayLayout.id,
            layouts: layouts,
            appRules: rules
        )
    }

    private static func appPreset(
        id: String,
        name: String,
        bundle: String,
        left: SliderBinding,
        right: SliderBinding,
        buttons: [PadButton]
    ) -> LayoutPreset {
        LayoutPreset(
            id: id,
            name: name,
            summary: "Layout tuned for \(name).",
            bundleIdentifier: bundle
        ) {
            PadLayout(
                name: name,
                presetIdentifier: id,
                leftSlider: SliderSlot(binding: left),
                rightSlider: SliderSlot(binding: right),
                buttons: buttons
            )
        }
    }
}

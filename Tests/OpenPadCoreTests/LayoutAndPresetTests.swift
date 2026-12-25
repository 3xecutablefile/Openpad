import XCTest
@testable import OpenPadCore

final class LayoutAndPresetTests: XCTestCase {
    func testShipsAtLeastTwentyPresets() {
        XCTAssertGreaterThanOrEqual(PresetCatalog.all.count, 20)
        let names = Set(PresetCatalog.all.map(\.name))
        for required in ["Everyday", "Media", "Browsing", "Writing", "Screenshots", "Presenter", "Mac Controls", "Minimal",
                         "Safari", "Chrome", "VS Code", "Cursor", "Xcode", "Terminal", "Finder", "Notes", "Music", "Spotify", "Figma", "Slack", "Notion"] {
            XCTAssertTrue(names.contains(required), "Missing preset \(required)")
        }
    }

    func testFactorySettingsIncludePerAppRules() {
        let settings = PresetCatalog.factorySettings()
        XCTAssertEqual(settings.triggerKey, .rightOption)
        XCTAssertFalse(settings.appRules.isEmpty)
        XCTAssertEqual(settings.layout(forBundleIdentifier: "com.apple.dt.Xcode").name, "Xcode")
        XCTAssertEqual(settings.layout(forBundleIdentifier: nil).name, "Everyday")
        XCTAssertEqual(settings.layout(forBundleIdentifier: nil).buttons.count, 1)
        XCTAssertEqual(settings.layout(forBundleIdentifier: nil).buttons.first?.label, "Play/Pause")
    }

    func testDefaultAndBuiltInPresetsUseOneTopButton() {
        XCTAssertEqual(PadLayout.defaultButtons.count, 1)
        XCTAssertEqual(PadLayout.defaultButtons.first?.action, .playPause)
        for preset in PresetCatalog.all {
            let layout = preset.makeLayout()
            if layout.zones.topButtons {
                XCTAssertEqual(layout.buttons.count, 1, "\(preset.name) should ship with one centered top button")
            } else {
                XCTAssertTrue(layout.buttons.isEmpty, "\(preset.name) disables the top bar")
            }
        }
    }

    func testExistingThreeButtonLayoutsStillHitTest() {
        let buttons = [
            PadButton(label: "Previous", action: .previousTrack),
            PadButton(label: "Play/Pause", action: .playPause),
            PadButton(label: "Next", action: .nextTrack)
        ]
        XCTAssertEqual(ButtonRow.button(atX: 0.10, buttons: buttons)?.label, "Previous")
        XCTAssertEqual(ButtonRow.button(atX: 0.50, buttons: buttons)?.label, "Play/Pause")
        XCTAssertEqual(ButtonRow.button(atX: 0.90, buttons: buttons)?.label, "Next")
    }

    func testLayoutJSONRoundTrip() throws {
        let layout = PresetCatalog.browsing.makeLayout()
        let data = try LayoutCodec.exportLayout(layout)
        let decoded = try LayoutCodec.importLayout(from: data)
        XCTAssertEqual(decoded.name, layout.name)
        XCTAssertEqual(decoded.buttons.map(\.label), layout.buttons.map(\.label))
        XCTAssertEqual(decoded.leftSlider.binding, layout.leftSlider.binding)
        let json = String(data: data, encoding: .utf8) ?? ""
        XCTAssertTrue(json.contains("Browsing"))
    }

    func testSettingsJSONRoundTrip() throws {
        let settings = PresetCatalog.factorySettings()
        let data = try LayoutCodec.exportSettings(settings)
        let decoded = try LayoutCodec.importSettings(from: data)
        XCTAssertEqual(decoded.layouts.count, settings.layouts.count)
        XCTAssertEqual(decoded.appRules.count, settings.appRules.count)
    }

    func testModifierDefaultAndDeviceFlags() {
        XCTAssertTrue(ModifierKey.rightOption.isHeld(in: 0x40))
        XCTAssertFalse(ModifierKey.rightOption.isHeld(in: 0x20))
        XCTAssertTrue(ModifierKey.fn.isHeld(in: 0x0080_0000))
        XCTAssertEqual(ModifierKey.rightOption.displayName, "Right Option")
    }

    func testActionCatalogCoversRequiredFamilies() {
        let titles = Set(ActionCatalog.items.map(\.title))
        for required in ["Play/Pause", "Mission Control", "Copy", "New Tab", "Screenshot", "Lock Screen"] {
            XCTAssertTrue(titles.contains(required), "Missing action \(required)")
        }
    }
}

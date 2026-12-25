import XCTest
@testable import OpenPadCore

final class GUISupportTests: XCTestCase {
    func testLegacySettingsJSONStillLoadsWithoutNewKeys() throws {
        let settings = PresetCatalog.factorySettings()
        let data = try LayoutCodec.exportSettings(settings)
        var object = try XCTUnwrap(JSONSerialization.jsonObject(with: data) as? [String: Any])
        for key in ["triggerMode", "closeWindowBehavior", "hudOpacity", "hudScale", "customPresets", "freezeCursorWhileActive"] {
            object.removeValue(forKey: key)
        }
        if var layouts = object["layouts"] as? [[String: Any]] {
            for index in layouts.indices {
                if var buttons = layouts[index]["buttons"] as? [[String: Any]] {
                    for buttonIndex in buttons.indices {
                        buttons[buttonIndex].removeValue(forKey: "symbolName")
                        buttons[buttonIndex].removeValue(forKey: "tintHex")
                        buttons[buttonIndex].removeValue(forKey: "isEnabled")
                    }
                    layouts[index]["buttons"] = buttons
                }
            }
            object["layouts"] = layouts
        }
        let stripped = try JSONSerialization.data(withJSONObject: object)
        let decoded = try LayoutCodec.importSettings(from: stripped)
        XCTAssertEqual(decoded.triggerKey, .rightOption)
        XCTAssertEqual(decoded.triggerMode, .hold)
        XCTAssertEqual(decoded.closeWindowBehavior, .keepInDock)
        XCTAssertEqual(decoded.hudOpacity, 1, accuracy: 0.001)
        XCTAssertEqual(decoded.hudScale, 1, accuracy: 0.001)
        XCTAssertTrue(decoded.customPresets.isEmpty)
        XCTAssertTrue(decoded.freezeCursorWhileActive)
        XCTAssertEqual(decoded.layouts.first?.buttons.first?.isEnabled, true)
        XCTAssertNil(decoded.layouts.first?.buttons.first?.symbolName)
    }

    func testLegacyPadButtonJSONStillLoads() throws {
        let json = """
        {"id":"00000000-0000-0000-0000-000000000001","label":"Play","action":{"playPause":{}},"relativeWidth":1}
        """.data(using: .utf8)!
        let button = try JSONDecoder().decode(PadButton.self, from: json)
        XCTAssertEqual(button.label, "Play")
        XCTAssertEqual(button.action, .playPause)
        XCTAssertTrue(button.isEnabled)
        XCTAssertNil(button.symbolName)
        XCTAssertNil(button.tintHex)
    }

    func testSettingsRoundTripPreservesGUIFields() throws {
        var settings = PresetCatalog.factorySettings()
        settings.triggerMode = .toggle
        settings.closeWindowBehavior = .menuBarOnly
        settings.hudOpacity = 0.7
        settings.hudScale = 1.2
        settings.freezeCursorWhileActive = false
        settings.layouts[0].buttons[0].symbolName = "backward.fill"
        settings.layouts[0].buttons[0].tintHex = "#FF5500"
        settings.layouts[0].buttons[0].isEnabled = false
        settings.customPresets = [
            CustomPreset(name: "Desk", layout: settings.layouts[0])
        ]
        let data = try LayoutCodec.exportSettings(settings)
        let decoded = try LayoutCodec.importSettings(from: data)
        XCTAssertEqual(decoded.triggerMode, .toggle)
        XCTAssertEqual(decoded.closeWindowBehavior, .menuBarOnly)
        XCTAssertEqual(decoded.hudOpacity, 0.7, accuracy: 0.001)
        XCTAssertEqual(decoded.hudScale, 1.2, accuracy: 0.001)
        XCTAssertFalse(decoded.freezeCursorWhileActive)
        XCTAssertEqual(decoded.layouts[0].buttons[0].symbolName, "backward.fill")
        XCTAssertEqual(decoded.layouts[0].buttons[0].tintHex, "#FF5500")
        XCTAssertFalse(decoded.layouts[0].buttons[0].isEnabled)
        XCTAssertEqual(decoded.customPresets.first?.name, "Desk")
    }

    func testConfigArchiveRejectsEmptyLayouts() {
        let json = """
        {"triggerKey":"rightOption","launchAtLogin":false,"hapticsEnabled":true,"hudMode":"minimal","hudPosition":"bottomCenter","paused":false,"recognitionThreshold":0.86,"defaultLayoutID":"00000000-0000-0000-0000-000000000099","layouts":[],"appRules":[],"globalShapes":[]}
        """.data(using: .utf8)!
        XCTAssertThrowsError(try ConfigArchive.importSettings(from: json))
    }

    func testConfigArchiveExportImportRoundTrip() throws {
        let settings = PresetCatalog.factorySettings()
        let data = try ConfigArchive.export(settings)
        let decoded = try ConfigArchive.importSettings(from: data)
        XCTAssertEqual(decoded.layouts.count, settings.layouts.count)
        XCTAssertEqual(decoded.defaultLayoutID, settings.defaultLayoutID)
    }

    func testURLValidationAcceptsHTTPAndRejectsGarbage() {
        XCTAssertTrue(URLValidation.isValid("https://openpad.app"))
        XCTAssertTrue(URLValidation.isValid("http://localhost:8080/path"))
        XCTAssertFalse(URLValidation.isValid("not a url"))
        XCTAssertFalse(URLValidation.isValid(""))
        XCTAssertFalse(URLValidation.isValid("ftp://example.com"))
    }

    func testShellCommandActionDisplayName() {
        let action = PadAction.runShellCommand("echo hi")
        XCTAssertEqual(action.displayName, "Run echo hi")
        XCTAssertFalse(action.requiresAccessibility)
    }

    func testTriggerGateHoldFollowsModifier() {
        var gate = TriggerGate(mode: .hold)
        XCTAssertTrue(gate.update(modifierHeld: true))
        XCTAssertTrue(gate.padActive)
        XCTAssertFalse(gate.update(modifierHeld: false))
        XCTAssertFalse(gate.padActive)
    }

    func testFactorySettingsFreezeCursorByDefault() {
        XCTAssertTrue(PresetCatalog.factorySettings().freezeCursorWhileActive)
        XCTAssertEqual(PresetCatalog.factorySettings().hudMode, .fullPad)
    }

    func testTriggerGateForceDeactivateWaitsForRelease() {
        var gate = TriggerGate(mode: .hold)
        XCTAssertTrue(gate.update(modifierHeld: true))
        gate.forceDeactivate()
        XCTAssertFalse(gate.padActive)
        XCTAssertFalse(gate.update(modifierHeld: true))
        XCTAssertFalse(gate.update(modifierHeld: false))
        XCTAssertTrue(gate.update(modifierHeld: true))
    }

    func testTriggerGateToggleFlipsOnPressOnly() {
        var gate = TriggerGate(mode: .toggle)
        XCTAssertTrue(gate.update(modifierHeld: true))
        XCTAssertTrue(gate.padActive)
        XCTAssertTrue(gate.update(modifierHeld: false))
        XCTAssertTrue(gate.padActive)
        XCTAssertFalse(gate.update(modifierHeld: true))
        XCTAssertFalse(gate.padActive)
    }

    func testDisabledTopButtonDoesNotFire() {
        var settings = PresetCatalog.factorySettings()
        settings.layouts[0].buttons[0].isEnabled = false
        settings.defaultLayoutID = settings.layouts[0].id
        let engine = PadEngine(settings: settings)
        _ = engine.setTriggerHeld(true)
        _ = engine.handleFrame(TrackpadFrame(touches: [TrackpadTouch(id: 1, x: 0.50, y: 0.95)]))
        let lifted = engine.handleFrame(TrackpadFrame(touches: []))
        XCTAssertTrue(lifted.actions.isEmpty)
    }

    func testActivityLogKeepsLastFiftyEntriesInMemory() {
        var log = ActivityLog(limit: 50)
        for index in 0..<55 {
            log.append(kind: .action, message: "event \(index)")
        }
        XCTAssertEqual(log.entries.count, 50)
        XCTAssertEqual(log.entries.first?.message, "event 5")
        XCTAssertEqual(log.entries.last?.message, "event 54")
        log.clear()
        XCTAssertTrue(log.entries.isEmpty)
    }

    func testShortcutDisplayUsesModifierGlyphs() {
        XCTAssertEqual(
            ShortcutFormatting.display(keyCode: 21, modifiers: [.command, .shift]),
            "⇧⌘4"
        )
        XCTAssertEqual(
            ShortcutFormatting.display(keyCode: 124, modifiers: .control),
            "⌃→"
        )
    }

    func testStarterPresetsIncludeRequestedProfiles() {
        let names = Set(PresetCatalog.starter.map(\.name))
        for required in ["Default / Productivity", "Media & Audio", "Developer", "Window & Spaces"] {
            XCTAssertTrue(names.contains(required), "Missing starter preset \(required)")
        }
    }

    func testCustomPresetRenameDuplicateDeleteHelpers() {
        var settings = PresetCatalog.factorySettings()
        let saved = CustomPresetLibrary.saveCurrent(name: "Mine", from: settings)
        settings.customPresets.append(saved)
        XCTAssertEqual(settings.customPresets.count, 1)

        CustomPresetLibrary.rename(id: saved.id, to: "Renamed", in: &settings)
        XCTAssertEqual(settings.customPresets.first?.name, "Renamed")

        let copy = CustomPresetLibrary.duplicate(id: saved.id, in: &settings)
        XCTAssertEqual(settings.customPresets.count, 2)
        XCTAssertEqual(copy?.name, "Renamed Copy")

        CustomPresetLibrary.delete(id: saved.id, in: &settings)
        XCTAssertEqual(settings.customPresets.count, 1)
        XCTAssertEqual(settings.customPresets.first?.id, copy?.id)
    }
}

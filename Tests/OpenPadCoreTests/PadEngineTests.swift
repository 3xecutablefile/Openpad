import XCTest
@testable import OpenPadCore

final class PadEngineTests: XCTestCase {
    func testTrackpadPassesThroughUntilModifierHeld() {
        let engine = PadEngine()
        let output = engine.handleFrame(frame(x: 0.96, y: 0.4))
        XCTAssertFalse(output.suppressPointer)
        XCTAssertTrue(output.actions.isEmpty)
    }

    func testSingleFingerOnEnabledSliderSuppressesPointer() {
        let engine = PadEngine()
        _ = engine.setTriggerHeld(true)
        let output = engine.handleFrame(frame(x: 0.97, y: 0.40))
        XCTAssertTrue(output.suppressPointer)
        XCTAssertEqual(output.hud.activeZone, .rightEdge)
    }

    func testMultiFingerAlwaysPassesThrough() {
        let engine = PadEngine()
        _ = engine.setTriggerHeld(true)
        let frame = TrackpadFrame(touches: [
            TrackpadTouch(id: 1, x: 0.97, y: 0.4),
            TrackpadTouch(id: 2, x: 0.90, y: 0.5)
        ])
        let output = engine.handleFrame(frame)
        XCTAssertFalse(output.suppressPointer)
        XCTAssertTrue(output.actions.isEmpty)
    }

    func testDisabledZoneDoesNotSuppress() {
        var settings = PresetCatalog.factorySettings()
        settings.layouts[0].zones.rightEdge = false
        settings.defaultLayoutID = settings.layouts[0].id
        let engine = PadEngine(settings: settings)
        _ = engine.setTriggerHeld(true)
        let output = engine.handleFrame(frame(x: 0.97, y: 0.4))
        XCTAssertFalse(output.suppressPointer)
    }

    func testSliderDragEmitsVolumeStepsAndHaptic() {
        let engine = PadEngine()
        _ = engine.setTriggerHeld(true)
        _ = engine.handleFrame(frame(x: 0.97, y: 0.20))
        let moved = engine.handleFrame(frame(x: 0.97, y: 0.40))
        XCTAssertTrue(moved.actions.contains(.volumeUp))
        XCTAssertTrue(moved.hapticTick)
    }

    func testSliderClutchContinuesFromPreviousPositionAfterLift() {
        let engine = PadEngine()
        _ = engine.setTriggerHeld(true)
        _ = engine.handleFrame(frame(x: 0.97, y: 0.70))
        let firstDrag = engine.handleFrame(frame(x: 0.97, y: 0.40))
        XCTAssertEqual(firstDrag.hud.sliderLevel ?? -1, 0.40, accuracy: 0.001)
        XCTAssertEqual(firstDrag.hud.finger?.y ?? -1, 0.40, accuracy: 0.001)
        XCTAssertTrue(firstDrag.actions.contains(.volumeDown))

        _ = engine.handleFrame(TrackpadFrame(touches: []))

        let reTouch = engine.handleFrame(frame(x: 0.97, y: 0.80))
        XCTAssertEqual(reTouch.hud.sliderLevel ?? -1, 0.40, accuracy: 0.001)
        XCTAssertEqual(reTouch.hud.finger?.y ?? -1, 0.40, accuracy: 0.001)
        XCTAssertTrue(reTouch.actions.isEmpty)

        let secondDrag = engine.handleFrame(frame(x: 0.97, y: 0.50))
        XCTAssertEqual(secondDrag.hud.sliderLevel ?? -1, 0.10, accuracy: 0.001)
        XCTAssertEqual(secondDrag.hud.finger?.y ?? -1, 0.10, accuracy: 0.001)
        XCTAssertTrue(secondDrag.actions.contains(.volumeDown))
        XCTAssertFalse(secondDrag.actions.contains(.volumeUp))
    }

    func testSliderClutchResetsOnlyWhenPadDeactivates() {
        let engine = PadEngine()
        _ = engine.setTriggerHeld(true)
        _ = engine.handleFrame(frame(x: 0.97, y: 0.70))
        _ = engine.handleFrame(frame(x: 0.97, y: 0.40))
        _ = engine.handleFrame(TrackpadFrame(touches: []))
        _ = engine.setTriggerHeld(false)

        _ = engine.setTriggerHeld(true)
        let restarted = engine.handleFrame(frame(x: 0.97, y: 0.80))
        XCTAssertEqual(restarted.hud.sliderLevel ?? -1, 0.80, accuracy: 0.001)
        XCTAssertEqual(restarted.hud.finger?.y ?? -1, 0.80, accuracy: 0.001)
    }

    func testTopButtonFiresOnLift() {
        let engine = PadEngine()
        _ = engine.setTriggerHeld(true)
        _ = engine.handleFrame(frame(x: 0.50, y: 0.95))
        let lifted = engine.handleFrame(TrackpadFrame(touches: []))
        XCTAssertEqual(lifted.actions, [.playPause])
    }

    func testUnrecognizedStrokeFiresNothing() {
        let engine = PadEngine()
        _ = engine.setTriggerHeld(true)
        _ = engine.handleFrame(frame(x: 0.30, y: 0.30))
        _ = engine.handleFrame(frame(x: 0.70, y: 0.32))
        _ = engine.handleFrame(frame(x: 0.28, y: 0.70))
        _ = engine.handleFrame(frame(x: 0.72, y: 0.40))
        let lifted = engine.handleFrame(TrackpadFrame(touches: []))
        XCTAssertTrue(lifted.actions.isEmpty)
    }

    func testCircleStrokeFiresMissionControl() {
        let engine = PadEngine()
        _ = engine.setTriggerHeld(true)
        for point in ShapeLibrary.circlePoints() {
            _ = engine.handleFrame(frame(x: point.x, y: point.y))
        }
        let lifted = engine.handleFrame(TrackpadFrame(touches: []))
        XCTAssertEqual(lifted.actions, [.missionControl])
    }

    func testReleasingModifierRestoresNormalTrackpad() {
        let engine = PadEngine()
        _ = engine.setTriggerHeld(true)
        _ = engine.handleFrame(frame(x: 0.97, y: 0.4))
        _ = engine.setTriggerHeld(false)
        let output = engine.handleFrame(frame(x: 0.97, y: 0.5))
        XCTAssertFalse(output.suppressPointer)
    }

    func testPerAppLayoutFallsBackToDefault() {
        let settings = PresetCatalog.factorySettings()
        let engine = PadEngine(settings: settings)
        engine.setFrontmostBundleIdentifier("com.apple.Safari")
        XCTAssertEqual(engine.currentLayout.name, "Safari")
        engine.setFrontmostBundleIdentifier("com.unknown.app")
        XCTAssertEqual(engine.currentLayout.name, "Everyday")
    }

    func testEnteringAZoneEmitsHapticTick() {
        let engine = PadEngine()
        _ = engine.setTriggerHeld(true)
        let output = engine.handleFrame(frame(x: 0.97, y: 0.40))
        XCTAssertTrue(output.hapticTick)
        XCTAssertEqual(output.hud.activeZone, .rightEdge)
        XCTAssertEqual(output.hud.finger, PadPoint(x: 0.97, y: 0.40))
    }

    func testTopButtonHoverShowsActionBeforeLift() {
        let engine = PadEngine()
        _ = engine.setTriggerHeld(true)
        let hovered = engine.handleFrame(frame(x: 0.50, y: 0.95))
        XCTAssertEqual(hovered.hud.hoveredButton, "Play/Pause")
        XCTAssertEqual(hovered.hud.hoveredAction, "Play/Pause")
        XCTAssertTrue(hovered.actions.isEmpty)
        let lifted = engine.handleFrame(TrackpadFrame(touches: []))
        XCTAssertEqual(lifted.actions, [.playPause])
        XCTAssertTrue(lifted.hud.confirmationFlash)
    }

    func testSingleCenteredTopButtonFiresFromEitherSide() {
        let engine = PadEngine()
        _ = engine.setTriggerHeld(true)
        XCTAssertEqual(engine.currentLayout.buttons.count, 1)
        _ = engine.handleFrame(frame(x: 0.08, y: 0.95))
        let leftLift = engine.handleFrame(TrackpadFrame(touches: []))
        XCTAssertEqual(leftLift.actions, [.playPause])

        _ = engine.handleFrame(frame(x: 0.92, y: 0.95))
        let rightLift = engine.handleFrame(TrackpadFrame(touches: []))
        XCTAssertEqual(rightLift.actions, [.playPause])
    }

    func testPausedEngineIgnoresTouches() {
        let engine = PadEngine()
        engine.setPaused(true)
        _ = engine.setTriggerHeld(true)
        let output = engine.handleFrame(frame(x: 0.97, y: 0.4))
        XCTAssertFalse(output.suppressPointer)
    }

    func testMockProviderDeliversFramesWithoutHardware() throws {
        let provider = MockTrackpadInputProvider()
        var received: TrackpadFrame?
        provider.onFrame = { received = $0 }
        try provider.start()
        provider.emitTouches([TrackpadTouch(id: 7, x: 0.2, y: 0.3)])
        XCTAssertEqual(received?.touches.first?.id, 7)
        provider.stop()
        XCTAssertFalse(provider.isRunning)
    }

    private func frame(x: Double, y: Double) -> TrackpadFrame {
        TrackpadFrame(touches: [TrackpadTouch(id: 1, x: x, y: y)])
    }
}

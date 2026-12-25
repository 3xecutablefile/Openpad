import XCTest
@testable import OpenPadCore

final class SliderEngineTests: XCTestCase {
    func testQuantizesTravelIntoSteps() {
        var engine = SliderEngine(configuration: SliderConfiguration(stepSize: 0.1))
        engine.begin(at: 0.10)
        let first = engine.update(position: 0.10)
        XCTAssertEqual(first.steps, 0)

        let up = engine.update(position: 0.31)
        XCTAssertEqual(up.steps, 2)
        XCTAssertTrue(up.didTick)

        let down = engine.update(position: 0.09)
        XCTAssertEqual(down.steps, -2)
    }

    func testInvertFlipsDirection() {
        var engine = SliderEngine(configuration: SliderConfiguration(stepSize: 0.1, invert: true))
        engine.begin(at: 0.2)
        let update = engine.update(position: 0.5)
        XCTAssertLessThan(update.steps, 0)
    }

    func testVolumeBindingMapsStepsToActions() {
        XCTAssertEqual(SliderBinding.volume.action(for: 1), .volumeUp)
        XCTAssertEqual(SliderBinding.volume.action(for: -1), .volumeDown)
        XCTAssertEqual(SliderBinding.switchTabs.action(for: 1), .nextTab)
        XCTAssertEqual(SliderBinding.undoRedo.action(for: -1), .undo)
    }
}

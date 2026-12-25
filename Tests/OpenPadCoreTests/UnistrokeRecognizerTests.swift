import XCTest
@testable import OpenPadCore

final class UnistrokeRecognizerTests: XCTestCase {
    func testRecognizesBuiltInCircle() {
        let shapes = ShapeLibrary.builtInShapes()
        let match = ShapeLibrary.match(stroke: jitter(ShapeLibrary.circlePoints()), shapes: shapes, threshold: 0.80)
        XCTAssertEqual(match?.shape.name, "Circle")
        XCTAssertGreaterThan(match?.score ?? 0, 0.80)
    }

    func testRecognizesCheckmark() {
        let match = ShapeLibrary.match(
            stroke: jitter(ShapeLibrary.checkmarkPoints()),
            shapes: ShapeLibrary.builtInShapes(),
            threshold: 0.80
        )
        XCTAssertEqual(match?.shape.name, "Checkmark")
    }

    func testRecognizesZ() {
        let match = ShapeLibrary.match(
            stroke: jitter(ShapeLibrary.zPoints()),
            shapes: ShapeLibrary.builtInShapes(),
            threshold: 0.80
        )
        XCTAssertEqual(match?.shape.name, "Z")
    }

    func testRecognizesSwipeUpAndRejectsSwipeDown() {
        let shapes = ShapeLibrary.builtInShapes()
        let up = ShapeLibrary.match(stroke: ShapeLibrary.swipeUpPoints(), shapes: shapes, threshold: 0.80)
        XCTAssertEqual(up?.shape.name, "Swipe Up")

        let downPoints = ShapeLibrary.swipeUpPoints().map { PadPoint(x: $0.x, y: 1 - $0.y) }
        let down = ShapeLibrary.match(stroke: downPoints, shapes: shapes, threshold: 0.86)
        XCTAssertNotEqual(down?.shape.name, "Swipe Up")
    }

    func testUnrecognizedScribbleDoesNothing() {
        let scribble = [
            PadPoint(x: 0.2, y: 0.2),
            PadPoint(x: 0.8, y: 0.25),
            PadPoint(x: 0.25, y: 0.7),
            PadPoint(x: 0.7, y: 0.3),
            PadPoint(x: 0.3, y: 0.8)
        ]
        let match = ShapeLibrary.match(stroke: scribble, shapes: ShapeLibrary.builtInShapes(), threshold: 0.90)
        XCTAssertNil(match)
    }

    func testTrainerRequiresThreeSamplesAndWarnsOnSimilarity() {
        var trainer = ShapeTrainer()
        XCTAssertFalse(trainer.addSample([PadPoint(x: 0, y: 0)]))
        XCTAssertTrue(trainer.addSample(ShapeLibrary.circlePoints()))
        XCTAssertTrue(trainer.addSample(jitter(ShapeLibrary.circlePoints())))
        XCTAssertTrue(trainer.addSample(ShapeLibrary.circlePoints()))
        XCTAssertTrue(trainer.isComplete)
        let warning = trainer.similarityWarning(against: ShapeLibrary.builtInShapes())
        XCTAssertEqual(warning?.shape.name, "Circle")
        let shape = trainer.makeShape(name: "My Circle", action: .spotlight)
        XCTAssertEqual(shape?.templates.count, 3)
    }

    private func jitter(_ points: [PadPoint]) -> [PadPoint] {
        points.enumerated().map { index, point in
            let delta = (index % 2 == 0) ? 0.008 : -0.006
            return PadPoint(x: point.x + delta, y: point.y - delta / 2)
        }
    }
}

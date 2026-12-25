import XCTest
@testable import OpenPadCore

final class ButtonRowTests: XCTestCase {
    func testEqualWidthsWhenMoreThanThreeButtons() {
        let buttons = (0..<4).map { PadButton(label: "B\($0)", action: .none, relativeWidth: $0 == 0 ? 4 : 1) }
        let widths = ButtonRow.normalizedWidths(for: buttons)
        XCTAssertEqual(widths.count, 4)
        for width in widths {
            XCTAssertEqual(width, 0.25, accuracy: 0.0001)
        }
    }

    func testRelativeWidthsHonoredForThreeOrFewer() {
        let buttons = [
            PadButton(label: "A", action: .none, relativeWidth: 1),
            PadButton(label: "B", action: .none, relativeWidth: 2),
            PadButton(label: "C", action: .none, relativeWidth: 1)
        ]
        let widths = ButtonRow.normalizedWidths(for: buttons)
        XCTAssertEqual(widths[0], 0.25, accuracy: 0.0001)
        XCTAssertEqual(widths[1], 0.50, accuracy: 0.0001)
        XCTAssertEqual(widths[2], 0.25, accuracy: 0.0001)
        XCTAssertEqual(ButtonRow.button(atX: 0.10, buttons: buttons)?.label, "A")
        XCTAssertEqual(ButtonRow.button(atX: 0.50, buttons: buttons)?.label, "B")
        XCTAssertEqual(ButtonRow.button(atX: 0.90, buttons: buttons)?.label, "C")
    }

    func testButtonHysteresisAvoidsFlickerAtTheBoundary() {
        let buttons = [
            PadButton(label: "A", action: .none),
            PadButton(label: "B", action: .none),
            PadButton(label: "C", action: .none)
        ]
        XCTAssertEqual(ButtonRow.buttonIndex(atX: 0.34, buttons: buttons), 1)
        XCTAssertEqual(
            ButtonRow.buttonIndex(atX: 0.34, buttons: buttons, previous: 0, hysteresis: ButtonRow.defaultHysteresis),
            0
        )
        XCTAssertEqual(
            ButtonRow.buttonIndex(atX: 0.50, buttons: buttons, previous: 0, hysteresis: ButtonRow.defaultHysteresis),
            1
        )
    }
}

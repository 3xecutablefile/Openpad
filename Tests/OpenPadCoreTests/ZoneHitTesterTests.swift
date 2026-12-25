import XCTest
@testable import OpenPadCore

final class ZoneHitTesterTests: XCTestCase {
    func testTopBarWinsOverSideEdges() {
        let zone = ZoneHitTester.zone(at: PadPoint(x: 0.02, y: 0.95))
        XCTAssertEqual(zone, .topButtons)
    }

    func testLeftEdge() {
        XCTAssertEqual(ZoneHitTester.zone(at: PadPoint(x: 0.04, y: 0.5)), .leftEdge)
    }

    func testRightEdge() {
        XCTAssertEqual(ZoneHitTester.zone(at: PadPoint(x: 0.96, y: 0.5)), .rightEdge)
    }

    func testMiddleDrawPad() {
        XCTAssertEqual(ZoneHitTester.zone(at: PadPoint(x: 0.5, y: 0.5)), .middleDraw)
    }

    func testBottomEdgeWhenEnabled() {
        let enabled = ZoneEnablement(bottomEdge: true)
        XCTAssertEqual(
            ZoneHitTester.zone(at: PadPoint(x: 0.5, y: 0.04), enabled: enabled),
            .bottomEdge
        )
    }

    func testDisabledZonesActLikeNormalTrackpad() {
        let enabled = ZoneEnablement(leftEdge: false, rightEdge: true, bottomEdge: false, topButtons: true, middleDraw: true)
        XCTAssertEqual(ZoneHitTester.zone(at: PadPoint(x: 0.03, y: 0.5), enabled: enabled), .none)
        XCTAssertEqual(ZoneHitTester.zone(at: PadPoint(x: 0.5, y: 0.03), enabled: enabled), .middleDraw)
    }

    func testDisabledMiddlePassesThrough() {
        let enabled = ZoneEnablement(middleDraw: false)
        XCTAssertEqual(ZoneHitTester.zone(at: PadPoint(x: 0.5, y: 0.5), enabled: enabled), .none)
    }

    func testHysteresisKeepsPreviousZoneNearTheBorder() {
        let metrics = ZoneMetrics()
        let justInsideMiddle = PadPoint(x: metrics.edgeWidth + 0.01, y: 0.5)
        XCTAssertEqual(ZoneHitTester.zone(at: justInsideMiddle, metrics: metrics), .middleDraw)
        XCTAssertEqual(
            ZoneHitTester.zone(
                at: justInsideMiddle,
                metrics: metrics,
                previous: .leftEdge,
                hysteresis: ZoneHitTester.defaultHysteresis
            ),
            .leftEdge
        )
    }

    func testHysteresisReleasesAfterLeavingTheBand() {
        let metrics = ZoneMetrics()
        let deepMiddle = PadPoint(x: 0.5, y: 0.5)
        XCTAssertEqual(
            ZoneHitTester.zone(
                at: deepMiddle,
                metrics: metrics,
                previous: .leftEdge,
                hysteresis: ZoneHitTester.defaultHysteresis
            ),
            .middleDraw
        )
    }
}

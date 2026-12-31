import XCTest

/// Starts the game in the simulator, plays with a finger. Pictures go to /tmp/play of the Mac.
final class PlayTest: XCTestCase {
    let app = XCUIApplication()
    var n = 0
    func shot(_ name: String) {
        n += 1
        let p = UIDevice.current.userInterfaceIdiom == .pad ? "iPad" : "iPhone"
        try? XCUIScreen.main.screenshot().pngRepresentation.write(to: URL(fileURLWithPath: String(format: "/tmp/play/%@-%02d-%@.png", p, n, name)))
    }
    func at(_ x: Double, _ y: Double) -> XCUICoordinate { app.coordinate(withNormalizedOffset: CGVector(dx: x, dy: y)) }
    func testPlay() {
        XCUIDevice.shared.orientation = .landscapeLeft
        app.launch(); sleep(60); shot("start")
        for i in 1...10 { at(0.90, 0.93).tap(); sleep(3); if i % 3 == 0 { shot("next") } }
        shot("play")
        at(0.13, 0.78).press(forDuration: 0.2, thenDragTo: at(0.13, 0.6), withVelocity: .slow, thenHoldForDuration: 4); shot("walked")
        XCUIDevice.shared.press(.home); sleep(3); app.activate(); sleep(5); shot("back-again")
        app.terminate(); app.launch(); sleep(45); shot("second-start")
        XCTAssertEqual(app.state, .runningForeground)
    }
}

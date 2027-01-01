import XCTest

final class Calls: XCTestCase {
    let given = ProcessInfo.processInfo.environment
    let foon = XCUIApplication(bundleIdentifier: "run.foon.dev")

    override func setUp() {
        continueAfterFailure = true
        foon.activate()
        XCTAssertTrue(foon.wait(for: .runningForeground, timeout: 60), "foon does not come to the front")
    }

    override func tearDown() {
        XCTAssertNotEqual(foon.state, .notRunning, "foon ended")
    }

    func rest(_ time: Double) { Thread.sleep(forTimeInterval: time) }

    func shot(_ name: String) {
        let file = "\(given["SHOTS"]!)/iPhone-\(name).png"
        try? XCUIScreen.main.screenshot().pngRepresentation.write(to: URL(fileURLWithPath: file))
    }

    func said(_ what: String) -> Bool {
        let said = (try? String(contentsOfFile: given["SAID"]!, encoding: .utf8)) ?? ""
        return said.range(of: what, options: .regularExpression) != nil
    }

    func hears(_ what: String, _ wait: Double = 30, line: UInt = #line) {
        let until = Date().addingTimeInterval(wait)
        while !said(what) {
            if Date() > until {
                shot("line-\(line)")
                XCTFail("the iPad did not say \(what)", line: line)
                return
            }
            rest(0.5)
        }
    }

    func press(_ name: String, wait: Double = 15, line: UInt = #line) {
        let button = foon.buttons[name].firstMatch
        if !button.waitForExistence(timeout: wait) {
            shot("line-\(line)")
            XCTFail("no \(name): \(foon.debugDescription)", line: line)
            return
        }
        button.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
    }

    /// The call's buttons hide over its pictures until a touch.
    func wake() {
        foon.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.35)).tap()
        rest(1)
    }

    func testCalling() {
        rest(4)
        shot("home")
        press("Check how you look")
        rest(4)
        shot("mirror")
        press("Close")
        press("Settings")
        rest(2)
        shot("settings")
        press("Internet")
        rest(2)
        shot("settings-internet")
        press("Close")
        foon.open(URL(string: given["LINK"]!)!)
        rest(3)
        shot("link")
        press("Call")
        hears("in the call with")
        rest(8)
        wake()
        shot("call")
        XCUIDevice.shared.orientation = .landscapeLeft
        rest(3)
        shot("call-turned")
        XCUIDevice.shared.orientation = .portrait
        rest(2)
        XCUIDevice.shared.press(.home)
        rest(8)
        XCTAssertFalse(said("the call ended"), "the call ended behind other apps")
        foon.activate()
        rest(4)
        wake()
        shot("call-again")
        press("Hang up")
        hears("the call ended")
        rest(5)
        shot("after")
    }

    func testMaking() {
        press("Make a link")
        rest(4)
        shot("made")
    }

    func testAnswering() {
        XCTAssertTrue(foon.buttons["Accept"].firstMatch.waitForExistence(timeout: 60), "it does not ring")
        shot("ringing")
        press("Accept")
        rest(8)
        wake()
        shot("answered")
    }
}

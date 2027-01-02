import XCTest

final class Calls: XCTestCase {
    let given = ProcessInfo.processInfo.environment
    let foon = XCUIApplication(bundleIdentifier: "run.foon.dev")

    override func setUp() {
        continueAfterFailure = false
        foon.launchEnvironment["FOON_TEST_CAMERA"] = given["CAMERA"]
        foon.activate()
        XCTAssertTrue(foon.wait(for: .runningForeground, timeout: 60), "foon does not come to the front")
    }

    override func tearDown() {
        XCTAssertNotEqual(foon.state, .notRunning, "foon ended")
    }

    func rest(_ time: Double) { Thread.sleep(forTimeInterval: time) }

    func stays(_ doing: String, line: UInt = #line) {
        if foon.state == .notRunning {
            XCTFail("foon ended \(doing)", line: line)
            foon.activate()
            rest(3)
        }
    }

    /// A slow simulator confirms some turns too late.
    func turn(to way: UIDeviceOrientation) {
        let slow = XCTExpectedFailure.Options()
        slow.isStrict = false
        slow.issueMatcher = { $0.compactDescription.contains("device orientation") }
        XCTExpectFailure("the simulator was slow", options: slow) { XCUIDevice.shared.orientation = way }
    }

    func turn(_ name: String) {
        turn(to: .landscapeLeft)
        rest(3)
        shot("\(name)-turned")
        turn(to: .portrait)
        rest(2)
        stays("as it turned: \(name)")
    }

    func shot(_ name: String) {
        let file = "\(given["SHOTS"]!)/iPhone-\(name).png"
        let slow = XCTExpectedFailure.Options()
        slow.isStrict = false
        slow.issueMatcher = { $0.compactDescription.contains("screenshot") }
        XCTExpectFailure("the simulator was slow", options: slow) {
            try? XCUIScreen.main.screenshot().pngRepresentation.write(to: URL(fileURLWithPath: file))
        }
    }

    func said(_ what: String) -> Bool {
        let said = (try? String(contentsOfFile: given["SHOTS"]! + "/ipad.log", encoding: .utf8)) ?? ""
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

    /// Presses again where a simulator loses the touch.
    func press(_ name: String, until next: String, line: UInt = #line) {
        for _ in 0..<3 {
            press(name, line: line)
            if foon.buttons[next].firstMatch.waitForExistence(timeout: 6) { return }
        }
        shot("line-\(line)")
        XCTFail("no \(next) after \(name): \(foon.debugDescription)", line: line)
    }

    /// The call's buttons hide over its pictures until a touch.
    func wake() {
        foon.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.35)).tap()
        rest(1)
    }

    /// Hang up's place, as it hides again sooner than a slow simulator finds it: a touch there brings it back, and the next presses it.
    func hangUp() {
        let place = foon.coordinate(withNormalizedOffset: CGVector(dx: 0.62, dy: 0.9))
        for _ in 0..<12 where !said("the call ended") {
            place.tap()
            rest(0.5)
        }
    }

    /// Both in one test, as each start of a test takes a minute or more.
    func testCalls() {
        calling()
        answering()
    }

    private func calling() {
        rest(4)
        shot("home")
        turn("home")
        press("Check how you look", until: "Close")
        rest(4)
        shot("mirror")
        turn("mirror")
        press("Close", until: "Settings")
        press("Settings", until: "Internet")
        rest(2)
        shot("settings")
        press("Internet")
        rest(2)
        shot("settings-internet")
        press("Close", until: "Make a link")
        // foon.open would start foon again, and wait for its own start in vain.
        XCUIDevice.shared.system.open(URL(string: given["LINK"]!)!)
        let open = XCUIApplication(bundleIdentifier: "com.apple.springboard").buttons["Open"].firstMatch
        if open.waitForExistence(timeout: 5) {
            open.tap()
        }
        rest(3)
        shot("link")
        press("Call")
        hears("in the call with")
        rest(8)
        wake()
        shot("call")
        turn("call")
        XCUIDevice.shared.press(.home)
        rest(8)
        stays("behind other apps")
        XCTAssertFalse(said("the call ended"), "the call ended behind other apps")
        foon.activate()
        rest(4)
        wake()
        shot("call-again")
        hangUp()
        hears("the call ended")
        rest(5)
        shot("after")
    }

    private func answering() {
        press("Make a link")
        rest(4)
        shot("made")
        // The iPad calls the link once this file is there.
        FileManager.default.createFile(atPath: given["SHOTS"]! + "/made", contents: nil)
        XCTAssertTrue(foon.buttons["Accept"].firstMatch.waitForExistence(timeout: 60), "it does not ring")
        shot("ringing")
        press("Accept")
        rest(8)
        wake()
        shot("answered")
    }
}

final class Typing: XCTestCase {
    func testName() {
        let foon = XCUIApplication(bundleIdentifier: "run.foon.dev")
        let shots = ProcessInfo.processInfo.environment["SHOTS"]!
        let shot = { (name: String) in
            try? XCUIScreen.main.screenshot().pngRepresentation.write(to: URL(fileURLWithPath: "\(shots)/iPad-\(name).png"))
        }
        foon.activate()
        let named = NSPredicate(format: "label == %@ OR value == %@", "Test iPad", "Test iPad")
        let field = foon.descendants(matching: .any).matching(named).firstMatch
        for _ in 0..<3 where !field.exists {
            let settings = foon.buttons["Settings"].firstMatch
            if settings.waitForExistence(timeout: 15) { settings.tap() }
            _ = field.waitForExistence(timeout: 6)
        }
        shot("settings")
        XCTAssertTrue(field.exists, "no field with the name: \(foon.debugDescription)")
        field.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5)).tap()
        _ = foon.keyboards.firstMatch.waitForExistence(timeout: 10)
        Thread.sleep(forTimeInterval: 2)
        shot("typing")
        foon.typeText("XY")
        Thread.sleep(forTimeInterval: 2)
        shot("typed")
        foon.buttons["Close"].firstMatch.tap()
        Thread.sleep(forTimeInterval: 2)
    }
}

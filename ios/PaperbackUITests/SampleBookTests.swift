import XCTest

// Expects a fresh install, as a reader new to Paperback has, with no book open or restored.
@MainActor
final class SampleBookTests: XCTestCase {
	func testTheSampleBookOpensFromTheWelcomeScreen() {
		let app = XCUIApplication()
		app.launch()
		let sample = app.buttons["Try a Sample Book"]
		XCTAssertTrue(sample.waitForExistence(timeout: 10))
		XCTAssertTrue(app.buttons["Open a Book"].exists)
		sample.tap()
		let tab = app.buttons.matching(NSPredicate(format: "label BEGINSWITH %@", "Alice")).firstMatch
		XCTAssertTrue(tab.waitForExistence(timeout: 10))
		app.buttons["Read"].tap()
		XCTAssertTrue(
			app.staticTexts.matching(NSPredicate(format: "label CONTAINS %@", "Alice")).firstMatch.waitForExistence(
				timeout: 10))
	}
}

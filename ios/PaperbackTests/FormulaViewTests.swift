import XCTest

@testable import Paperback

@MainActor
final class FormulaViewTests: XCTestCase {
	func testEachFormulaInAParagraphCanBeOpenedOnItsOwn() throws {
		let url = FileManager.default.temporaryDirectory.appending(path: "formula-view.html")
		let html =
			"<p>So <math><msup><mi>x</mi><mn>2</mn></msup></math> and <math><mi>y</mi></math>.</p><p><math><mi>z</mi></math></p>"
		try html.write(to: url, atomically: true, encoding: .utf8)
		let session = try DocumentSession.newFfi(
			filePath: url.path, password: "", forcedExtension: "", renderTablesInline: false, pageLayout: .automatic,
			display: DisplaySettings(hideImages: false, mathForm: .asciiMath, mathLanguage: "", removeBlankLines: false)
		)
		let layout = ReadingLayout(session: session)
		let units = layout.units(start: 0, count: layout.unitCount())
		var opened: [Int64] = []
		let actions = units[0].formulaActions { opened.append($0) }
		XCTAssertEqual(actions.map(\.name), ["Show Formula: x^2", "Show Formula: y"])
		XCTAssertFalse(units[0].isWholeFormula)
		_ = actions[1].actionHandler?(actions[1])
		XCTAssertEqual(opened, [units[0].formulas[1].position])
		XCTAssertTrue(units[1].isWholeFormula)
		XCTAssertEqual(units[1].formulaActions { _ in }.map(\.name), ["Show Formula"])
		let page = try XCTUnwrap(session.formulaPage(position: units[1].formulas[0].position, inWords: false))
		XCTAssertTrue(page.contains("<mi>z</mi>"), page)
		let viewer = FormulaViewController(page: page)
		viewer.loadViewIfNeeded()
		XCTAssertEqual(viewer.title, "Formula View")
	}
}

import XCTest

@testable import Paperback

@MainActor
final class BrailleExportTests: XCTestCase {
	private var dir: URL!
	private var viewModel: AppViewModel!

	override func setUp() async throws {
		dir = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
		try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
		viewModel = AppViewModel()
	}

	override func tearDown() async throws {
		for tab in viewModel.tabs where tab.url.path().hasPrefix(dir.path()) { viewModel.closeTab(tab) }
		viewModel.configManager.setAppString(key: "export_braille_table", value: "en-ueb-g2.ctb")
		viewModel.configManager.setAppInt(key: "export_braille_cells_per_line", value: 40)
		viewModel.configManager.flush()
		try? FileManager.default.removeItem(at: dir)
	}

	private func open(_ name: String, _ text: String) throws {
		let url = dir.appending(path: name)
		try text.write(to: url, atomically: true, encoding: .utf8)
		XCTAssertTrue(viewModel.openDocument(url: url, track: false))
	}

	func testATextIsExportedToBothFormats() async throws {
		try open("cat.txt", "The cat sat on the mat.")
		XCTAssertTrue(viewModel.canExportBraille)
		var choices = try XCTUnwrap(viewModel.brailleExportChoices(for: .brf))
		choices.table = "en-ueb-g1.ctb"
		choices.cellsPerLine = 30
		let exportedBrf = await viewModel.exportActiveDocument(as: .brf, with: choices)
		let brf = try XCTUnwrap(exportedBrf)
		XCTAssertEqual(brf.url.lastPathComponent, "cat.brf")
		XCTAssertFalse(brf.isWrongTable)
		XCTAssertTrue(try String(contentsOf: brf.url, encoding: .utf8).contains("CAT SAT ON THE MAT"))
		var book = try XCTUnwrap(viewModel.brailleExportChoices(for: .ebraille))
		XCTAssertEqual(book.table, "en-ueb-g1.ctb", "the code chosen last")
		XCTAssertEqual(book.cellsPerLine, 30)
		book.details = BookDetails(
			title: "The Cat", author: "A. Cat", copyrightDate: "2004", producer: "Quiet Press", isComplete: true)
		XCTAssertNil(missingBookDetail(details: book.details))
		let exportedBook = await viewModel.exportActiveDocument(as: .ebraille, with: book)
		XCTAssertEqual(try XCTUnwrap(exportedBook).url.lastPathComponent, "cat.ebrl")
	}

	func testACodeForAnotherLanguageIsDoubted() async throws {
		try open("russian.txt", "Кот сидел на коврике и смотрел в окно.")
		let choices = try XCTUnwrap(viewModel.brailleExportChoices(for: .brf))
		let export = await viewModel.exportActiveDocument(as: .brf, with: choices)
		XCTAssertTrue(try XCTUnwrap(export).isWrongTable)
	}

	func testABookInBrailleOffersNoCodes() throws {
		try open("cat.brf", "  ,! CAT SAT ON ! MAT4")
		XCTAssertTrue(viewModel.brailleTables(for: .brf).isEmpty)
	}

	func testCodesAreFoundByAnyWordsInTheirNames() {
		let tables = brailleExportTables(format: .brf)
		XCTAssertEqual(matchingTables(tables, "").count, tables.count)
		let english = matchingTables(tables, "grade ENGLISH")
		XCTAssertFalse(english.isEmpty)
		XCTAssertTrue(english.allSatisfy { $0.label.contains("English") })
		XCTAssertTrue(matchingTables(tables, "no such code").isEmpty)
	}
}

import XCTest

@testable import Paperback

@MainActor
final class EncodingTests: XCTestCase {
	private var dir: URL!

	override func setUp() async throws {
		dir = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
		try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
	}

	override func tearDown() async throws {
		try? FileManager.default.removeItem(at: dir)
	}

	private func cleanUp(_ viewModel: AppViewModel, _ urls: [URL]) {
		for tab in viewModel.tabs where urls.contains(tab.url) { viewModel.closeTab(tab) }
		for url in urls {
			let path = url.path(percentEncoded: false)
			viewModel.configManager.setDocumentEncoding(path: path, encoding: nil)
			viewModel.configManager.removeDocumentHistory(path: path)
		}
		viewModel.configManager.flush()
	}

	func testOnlyTextDocumentsOfferAnEncoding() throws {
		let text = dir.appending(path: "plain.txt")
		try "Alpha paragraph.".write(to: text, atomically: true, encoding: .utf8)
		let rich = dir.appending(path: "rich.rtf")
		try #"{\rtf1\ansi Alpha paragraph.}"#.write(to: rich, atomically: true, encoding: .utf8)
		let viewModel = AppViewModel()
		XCTAssertTrue(viewModel.openDocument(url: rich, track: false))
		XCTAssertTrue(viewModel.activeDocumentEncoding == nil)
		XCTAssertTrue(viewModel.openDocument(url: text, track: false))
		XCTAssertEqual(viewModel.activeDocumentEncoding, String??.some(nil))
		cleanUp(viewModel, [text, rich])
	}

	func testChoosingAnEncodingReadsTheDocumentAgainAndIsRemembered() async throws {
		let url = dir.appending(path: "russian.txt")
		// "Привет" in KOI8-R.
		try Data([0xF0, 0xD2, 0xC9, 0xD7, 0xC5, 0xD4]).write(to: url)
		let viewModel = AppViewModel()
		XCTAssertTrue(viewModel.openDocument(url: url, track: false))
		let tab = try XCTUnwrap(viewModel.activeTab)
		viewModel.setActiveDocumentEncoding("windows-1251")
		await viewModel.readAgainTask?.value
		XCTAssertEqual(viewModel.reading.currentSegmentText, "рТЙЧЕФ")
		viewModel.setActiveDocumentEncoding("KOI8-R")
		await viewModel.readAgainTask?.value
		XCTAssertEqual(viewModel.activeDocumentEncoding, String??.some("KOI8-R"))
		XCTAssertEqual(viewModel.activeTab?.id, tab.id, "read again in its own tab")
		XCTAssertEqual(viewModel.reading.currentSegmentText, "Привет")
		viewModel.closeTab(try XCTUnwrap(viewModel.activeTab))
		XCTAssertTrue(viewModel.openDocument(url: url, track: false))
		XCTAssertEqual(viewModel.reading.currentSegmentText, "Привет", "opened again in the encoding chosen for it")
		viewModel.setActiveDocumentEncoding(nil)
		await viewModel.readAgainTask?.value
		XCTAssertEqual(viewModel.activeDocumentEncoding, String??.some(nil))
		cleanUp(viewModel, [url])
	}
}

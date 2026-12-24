import XCTest

@testable import Paperback

@MainActor
final class MathFormTests: XCTestCase {
	func testChoosingAFormRewritesTheOpenBookInPlaceAndSpeechStaysInWords() async throws {
		let url = FileManager.default.temporaryDirectory.appending(path: "math-form.html")
		let html = "<p>First.</p><p>So <math><msup><mi>x</mi><mn>2</mn></msup></math> here.</p><p>Last.</p>"
		try html.write(to: url, atomically: true, encoding: .utf8)
		let viewModel = AppViewModel()
		viewModel.mathForm = .asciiMath
		XCTAssertTrue(viewModel.openDocument(url: url, track: false))
		let reading = viewModel.reading
		reading.currentNavUnit = .segment(.paragraph)
		reading.playNextSegment(speak: false)
		XCTAssertEqual(reading.currentSegmentText, "So x^2 here.")
		func spoken() -> String? {
			viewModel.activeSession?.spokenText(
				position: reading.ttsPosition, text: reading.currentSegmentText, voiceLanguage: "en-US")
		}
		XCTAssertEqual(spoken(), "So x squared here.")
		viewModel.mathForm = .nemeth
		await viewModel.readAgainTask?.value
		XCTAssertTrue(reading.currentSegmentText.hasPrefix("So "), reading.currentSegmentText)
		XCTAssertFalse(reading.currentSegmentText.contains("x"), reading.currentSegmentText)
		XCTAssertEqual(spoken(), "So x squared here.")
		viewModel.mathForm = .asciiMath
		await viewModel.readAgainTask?.value
		XCTAssertEqual(reading.currentSegmentText, "So x^2 here.")
		if let tab = viewModel.activeTab { viewModel.closeTab(tab) }
		viewModel.configManager.removeDocumentHistory(path: url.path(percentEncoded: false))
		viewModel.configManager.flush()
	}
}

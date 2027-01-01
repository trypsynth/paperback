import XCTest

@testable import Paperback

@MainActor
private final class MarkerUnitContext: ReadingContext {
	var activeSession: DocumentSession?
	var activeTitle: String? { "Test document" }
	var activeLineScrollIndex = 0
	var position: Int64 = 0
	func persistPosition(_ position: Int64) { self.position = position }
	func persistNavUnit(_ unit: NavigationUnit) {}
	func savedNavUnit(for tab: DocumentTab) -> NavigationUnit? { nil }
	let configManager = ConfigManagerFfi()
	var activeDocPath: String? { nil }
}

/// #1363: Play by a heading or page unit used to start with the next marker's title, and do nothing at all past the last one.
@MainActor
final class PlayByMarkerUnitTests: XCTestCase {
	// The controller holds its context weakly.
	private let context = MarkerUnitContext()

	private func book() throws -> DocumentSession {
		let chapters = (1...2).map { "<h1>Chapter \($0)</h1><p>Chapter \($0) opens.</p><p>Chapter \($0) ends.</p>" }
		let html = "<html><head><title>Book</title></head><body>\(chapters.joined())</body></html>"
		let url = FileManager.default.temporaryDirectory.appendingPathComponent("play-by-marker-unit.html")
		try html.write(to: url, atomically: true, encoding: .utf8)
		return try DocumentSession.newFfi(
			filePath: url.path, password: "", forcedExtension: "", renderTablesInline: false, pageLayout: .automatic,
			display: DisplaySettings(hideImages: false, mathForm: .asciiMath, mathLanguage: "", removeBlankLines: false)
		)
	}

	private func reader(at position: (DocumentSession) -> Int64) throws -> ReadingController {
		let session = try book()
		context.activeSession = session
		let reading = ReadingController()
		reading.context = context
		reading.start()
		reading.changeNavUnit(.segment(.heading))
		reading.ttsPosition = position(session)
		reading.refreshCurrentSegment()
		return reading
	}

	private func step(_ session: DocumentSession, from position: Int64, by type: SegmentTypeFfi) -> Int64 {
		session.readingStep(position: position, unit: .segment(segmentType: type), direction: .next).position
	}

	func testPlayPastTheLastHeadingReadsOn() throws {
		let reading = try reader { session in
			let lastHeading = self.step(session, from: 0, by: .heading)
			return self.step(session, from: lastHeading, by: .paragraph)
		}
		defer { reading.ttsManager.stop() }
		reading.togglePlayPause()
		XCTAssertTrue(reading.isPlayingNow)
	}
}

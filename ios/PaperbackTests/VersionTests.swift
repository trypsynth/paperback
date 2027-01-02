import SwiftUI
import XCTest

@testable import Paperback

@MainActor
final class VersionTests: XCTestCase {
	private struct Version {
		let language: String
		let label: String
		let title: String
		let verses: [String]
	}

	/// The Dutch joins two verses, so on the way back only where the reader came from tells them apart.
	private let versions = [
		Version(
			language: "en", label: "English", title: "The Mill",
			verses: ["The mill turns.", "The miller sings.", "Rain falls."]),
		Version(
			language: "nl", label: "Nederlands", title: "De molen",
			verses: ["De molen draait.", "De molenaar zingt en het regent."]),
		Version(
			language: "de", label: "Deutsch", title: "Die Mühle",
			verses: ["Die Mühle dreht.", "Der Müller singt.", "Regen fällt."]),
	]

	private var dir: URL!
	private var viewModel: AppViewModel!
	private var book: URL { dir.appending(path: "EPUB/en.opf") }

	override func setUp() async throws {
		dir = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
		viewModel = AppViewModel()
		try writeContainer(listing: versions)
		for version in versions {
			let package = """
				<package version="3.0" xmlns="http://www.idpf.org/2007/opf">
				<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
				<dc:title>\(version.title)</dc:title><dc:language>\(version.language)</dc:language>
				</metadata>
				<manifest>
				<item id="text" href="\(version.language).xhtml" media-type="application/xhtml+xml"/>
				</manifest>
				<spine><itemref idref="text"/></spine>
				</package>
				"""
			try write("EPUB/\(version.language).opf", package)
			let verses = version.verses.enumerated().map { "<p id=\"v\($0.offset + 1)\">\($0.element)</p>" }
			try write("EPUB/\(version.language).xhtml", page(verses.joined()))
		}
		let links = (1...3).map { verse in
			let places = versions.map { version in
				let id = min(verse, version.verses.count)
				let language = version.language
				return "<li><a href=\"\(language).xhtml#v\(id)\" epub:rendition=\"\(language).opf\"/></li>"
			}
			return "<ul>\(places.joined())</ul>"
		}
		try write("EPUB/mapping.xhtml", page("<nav epub:type=\"resource-map\">\(links.joined())</nav>"))
	}

	override func tearDown() async throws {
		for tab in viewModel.tabs where tab.url.path().hasPrefix(dir.path()) {
			viewModel.removeRecentDocument(url: tab.url)
		}
		try? FileManager.default.removeItem(at: dir)
	}

	private func writeContainer(listing versions: [Version]) throws {
		let rootfiles = versions.map { version in
			"""
			<rootfile full-path="EPUB/\(version.language).opf" media-type="application/oebps-package+xml"
				rendition:language="\(version.language)" rendition:label="\(version.label)"/>
			"""
		}
		let container = """
			<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"
				xmlns:rendition="http://www.idpf.org/2013/rendition">
			<rootfiles>\(rootfiles.joined())</rootfiles>
			<links><link rel="mapping" href="EPUB/mapping.xhtml" media-type="application/xhtml+xml"/></links>
			</container>
			"""
		try write("META-INF/container.xml", container)
	}

	private func write(_ name: String, _ contents: String) throws {
		let url = dir.appending(path: name)
		try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
		try contents.write(to: url, atomically: true, encoding: .utf8)
	}

	private func page(_ body: String) -> String {
		"""
		<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
		<head><title>-</title></head><body>\(body)</body></html>
		"""
	}

	private func position(of words: String) throws -> Int64 {
		let content = try XCTUnwrap(viewModel.activeSession).content()
		let start = try XCTUnwrap(content.range(of: words)).lowerBound
		return Int64(content.unicodeScalars.distance(from: content.startIndex, to: start))
	}

	func testSteppingGoesOnAtTheSamePassageInTheSameTabAndBackAtTheSameWords() async throws {
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		let tab = viewModel.activeTab
		XCTAssertEqual(viewModel.versions.map(\.label), versions.map(\.label))
		XCTAssertEqual(viewModel.currentVersion?.label, "English")
		viewModel.reading.goToPosition(try position(of: "Rain"))
		XCTAssertEqual(viewModel.stepVersion(forward: true)?.label, "Nederlands")
		XCTAssertEqual(viewModel.currentVersion?.label, "Nederlands", "while it is still being read")
		await viewModel.readAgainTask?.value
		XCTAssertEqual(viewModel.activeTab?.id, tab?.id)
		XCTAssertNotEqual(viewModel.activeTab, tab, "or the tab keeps its old title on the screen")
		XCTAssertEqual(viewModel.activeTab?.title, "De molen")
		XCTAssertEqual(viewModel.reading.ttsPosition, try position(of: "De molenaar"))
		viewModel.stepVersion(forward: false)
		await viewModel.readAgainTask?.value
		XCTAssertEqual(viewModel.activeTab?.title, "The Mill")
		XCTAssertEqual(viewModel.reading.ttsPosition, try position(of: "Rain"))
	}

	/// The words on the page of the Read screen in `view`; nil without one.
	private func wordsRead(in view: UIView) -> String? {
		if let book = view as? BookView {
			let labels = book.subviews.compactMap { $0 as? UILabel }.filter { !$0.isHidden }
			return labels.compactMap { $0.text }.joined(separator: " ")
		}
		for subview in view.subviews {
			if let words = wordsRead(in: subview) { return words }
		}
		return nil
	}

	/// Whether the Read screen in `window` shows `words` within five seconds.
	private func readScreen(in window: UIWindow, shows words: String) async throws -> Bool {
		for _ in 0..<100 {
			if wordsRead(in: window)?.contains(words) == true { return true }
			try await Task.sleep(for: .milliseconds(50))
		}
		return false
	}

	func testTheReadScreenGoesOnInTheVersionSteppedTo() async throws {
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		let wasTextMode = viewModel.reading.isTextMode
		viewModel.reading.isTextMode = true
		defer { viewModel.reading.isTextMode = wasTextMode }
		let scenes = UIApplication.shared.connectedScenes
		let window = UIWindow(windowScene: try XCTUnwrap(scenes.compactMap { $0 as? UIWindowScene }.first))
		window.rootViewController = UIHostingController(rootView: ContentView(viewModel: viewModel))
		window.isHidden = false
		defer { window.isHidden = true }
		let showsEnglish = try await readScreen(in: window, shows: "The mill turns.")
		XCTAssertTrue(showsEnglish)
		viewModel.stepVersion(forward: true)
		await viewModel.readAgainTask?.value
		let showsDutch = try await readScreen(in: window, shows: "De molen draait.")
		XCTAssertTrue(showsDutch)
	}

	func testABookOpensInTheVersionChosenLast() async throws {
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		viewModel.readVersion("EPUB/de.opf")
		await viewModel.readAgainTask?.value
		viewModel.closeTab(try XCTUnwrap(viewModel.activeTab))
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		XCTAssertEqual(viewModel.currentVersion?.label, "Deutsch")
		XCTAssertEqual(viewModel.activeTab?.title, "Die Mühle")
	}

	func testTheReaderIsBackAtTheSameWordsThoughTheBookWasClosedInAnotherVersion() async throws {
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		viewModel.reading.goToPosition(try position(of: "Rain"))
		viewModel.stepVersion(forward: true)
		await viewModel.readAgainTask?.value
		viewModel.closeTab(try XCTUnwrap(viewModel.activeTab))
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		XCTAssertEqual(viewModel.activeTab?.title, "De molen")
		XCTAssertEqual(viewModel.reading.ttsPosition, try position(of: "De molenaar"))
		viewModel.stepVersion(forward: false)
		await viewModel.readAgainTask?.value
		XCTAssertEqual(viewModel.reading.ttsPosition, try position(of: "Rain"))
	}

	func testQuickStepsEndInTheLastVersion() async throws {
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		viewModel.stepVersion(forward: true)
		viewModel.stepVersion(forward: true)
		XCTAssertEqual(viewModel.currentVersion?.label, "Deutsch")
		await viewModel.readAgainTask?.value
		XCTAssertEqual(viewModel.activeTab?.title, "Die Mühle")
		XCTAssertNil(viewModel.activeTab?.wantedVersion)
	}

	func testABookmarkShowsAtItsPassageInTheVersionSteppedTo() async throws {
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		viewModel.reading.goToPosition(try position(of: "The miller"))
		XCTAssertTrue(viewModel.reading.toggleBookmark())
		viewModel.stepVersion(forward: true)
		await viewModel.readAgainTask?.value
		XCTAssertEqual(viewModel.reading.bookmarks?.text.map(\.start), [try position(of: "De molenaar")])
		XCTAssertNotNil(viewModel.reading.bookmarkHere)
	}

	func testANoteBeingWrittenIsSavedAtItsPassageBeforeAnotherVersionIsRead() async throws {
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		viewModel.reading.goToPosition(try position(of: "The miller"))
		let note = viewModel.reading.noteTargetHere()
		viewModel.navigation.bookmarkNote = note
		viewModel.stepVersion(forward: true)
		try await Task.sleep(for: .milliseconds(500))
		XCTAssertEqual(viewModel.activeTab?.title, "The Mill")
		viewModel.reading.saveNote("Flour", for: note)
		viewModel.navigation.bookmarkNote = nil
		await viewModel.readAgainTask?.value
		XCTAssertEqual(viewModel.activeTab?.title, "De molen")
		let bookmark = try XCTUnwrap(viewModel.reading.bookmarks?.text.first)
		XCTAssertEqual(bookmark.start, try position(of: "De molenaar"))
		XCTAssertEqual(bookmark.note, "Flour")
	}

	func testSteppingThereAndBackBeforeItHasBeenReadLeavesTheBookAsItIs() async throws {
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		let session = viewModel.activeSession
		viewModel.stepVersion(forward: true)
		XCTAssertEqual(viewModel.stepVersion(forward: false)?.label, "English")
		XCTAssertNil(viewModel.activeTab?.wantedVersion)
		await viewModel.readAgainTask?.value
		XCTAssertTrue(viewModel.activeSession === session)
	}

	func testAVersionIsReadThoughThePageLayoutChangesMeanwhile() async throws {
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		viewModel.stepVersion(forward: true)
		// Lets the read start.
		await Task.yield()
		viewModel.pageLayout = .lines
		defer { viewModel.pageLayout = .automatic }
		await viewModel.readAgainTask?.value
		XCTAssertEqual(viewModel.activeTab?.title, "De molen")
	}

	func testImportedSettingsReadTheBookOnInTheVersionTheyName() async throws {
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		viewModel.readVersion("EPUB/nl.opf")
		await viewModel.readAgainTask?.value
		let settings = try XCTUnwrap(viewModel.exportActiveDocumentSettings())
		defer { try? FileManager.default.removeItem(at: settings) }
		viewModel.readVersion("EPUB/en.opf")
		await viewModel.readAgainTask?.value
		XCTAssertTrue(viewModel.importActiveDocumentSettings(from: settings))
		await viewModel.readAgainTask?.value
		XCTAssertEqual(viewModel.activeTab?.title, "De molen")
	}

	func testAVersionThatCannotBeReadLeavesTheReaderWhereTheyWereAndIsPassedOverUntilItCan() async throws {
		let package = try String(contentsOf: dir.appending(path: "EPUB/nl.opf"), encoding: .utf8)
		try write("EPUB/nl.opf", "broken")
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		viewModel.stepVersion(forward: true)
		await viewModel.readAgainTask?.value
		XCTAssertEqual(viewModel.currentVersion?.label, "English")
		XCTAssertEqual(viewModel.activeTab?.title, "The Mill")
		XCTAssertEqual(viewModel.stepVersion(forward: true)?.label, "Deutsch")
		await viewModel.readAgainTask?.value
		try write("EPUB/nl.opf", package)
		viewModel.readVersion("EPUB/nl.opf")
		await viewModel.readAgainTask?.value
		XCTAssertEqual(viewModel.activeTab?.title, "De molen")
		viewModel.stepVersion(forward: true)
		await viewModel.readAgainTask?.value
		XCTAssertEqual(viewModel.stepVersion(forward: false)?.label, "Nederlands")
		await viewModel.readAgainTask?.value
	}

	func testASettingChangedWhileAVersionTurnsOutUnreadableStillShows() async throws {
		try write("EPUB/nl.opf", "broken")
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		let session = viewModel.activeSession
		viewModel.stepVersion(forward: true)
		viewModel.removeBlankLines.toggle()
		defer { viewModel.removeBlankLines.toggle() }
		var last: Task<Void, Never>?
		while let task = viewModel.readAgainTask, task != last {
			await task.value
			last = task
		}
		XCTAssertEqual(viewModel.currentVersion?.label, "English")
		XCTAssertFalse(viewModel.activeSession === session, "the book is read again with the setting")
	}

	func testAVersionNoLongerInTheBookLeavesTheReaderWhereTheyWere() async throws {
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		try writeContainer(listing: versions.filter { $0.language != "de" })
		viewModel.readVersion("EPUB/de.opf")
		await viewModel.readAgainTask?.value
		XCTAssertNil(viewModel.activeTab?.wantedVersion)
		XCTAssertEqual(viewModel.currentVersion?.label, "English")
		XCTAssertEqual(viewModel.activeTab?.title, "The Mill")
	}

	func testAVersionTurnedOffIsPassedOverButCanStillBeChosen() async throws {
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		viewModel.setVersion("EPUB/nl.opf", passedOver: true)
		XCTAssertEqual(viewModel.passedOverVersions, ["EPUB/nl.opf"])
		XCTAssertEqual(viewModel.stepVersion(forward: true)?.label, "Deutsch")
		await viewModel.readAgainTask?.value
		viewModel.readVersion("EPUB/nl.opf")
		await viewModel.readAgainTask?.value
		XCTAssertEqual(viewModel.activeTab?.title, "De molen")
		viewModel.setVersion("EPUB/nl.opf", passedOver: false)
		XCTAssertEqual(viewModel.passedOverVersions, [])
	}

	func testTheLastVersionLeftOnCannotBeTurnedOff() throws {
		XCTAssertTrue(viewModel.openDocument(url: book, track: false))
		let onlyOneOn = { self.viewModel.versions.filter { self.viewModel.isOnlyVersionOn($0) }.map(\.label) }
		viewModel.setVersion("EPUB/nl.opf", passedOver: true)
		XCTAssertEqual(onlyOneOn(), [])
		viewModel.setVersion("EPUB/en.opf", passedOver: true)
		XCTAssertEqual(onlyOneOn(), ["Deutsch"])
		viewModel.setVersion("EPUB/nl.opf", passedOver: false)
		XCTAssertEqual(onlyOneOn(), [])
	}

	func testABookWithOneVersionHasNothingToStepTo() throws {
		try write("plain.txt", "Alpha paragraph.")
		XCTAssertTrue(viewModel.openDocument(url: dir.appending(path: "plain.txt"), track: false))
		XCTAssertTrue(viewModel.versions.isEmpty)
		XCTAssertNil(viewModel.currentVersion)
		XCTAssertFalse(viewModel.stepVersionAloud(forward: true))
	}
}

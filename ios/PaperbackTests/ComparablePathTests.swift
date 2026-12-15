import XCTest

@testable import Paperback

final class ComparablePathTests: XCTestCase {
	/// iOS names the app's own folder with or without /private in front, and a book reopened at launch came back under the other name, so it was listed twice and shown closed while open.
	func testAPathWithAndWithoutPrivateIsOneFile() {
		XCTAssertEqual(
			AppViewModel.comparablePath(URL(fileURLWithPath: "/private/tmp")),
			AppViewModel.comparablePath(URL(fileURLWithPath: "/tmp")))
	}

	func testDifferentFilesStayDifferent() {
		XCTAssertNotEqual(
			AppViewModel.comparablePath(URL(fileURLWithPath: "/tmp/a.epub")),
			AppViewModel.comparablePath(URL(fileURLWithPath: "/tmp/b.epub")))
	}

	func testDotsAndDoubleSlashesAreTidied() {
		XCTAssertEqual(
			AppViewModel.comparablePath(URL(fileURLWithPath: "/tmp/books/../a.epub")),
			AppViewModel.comparablePath(URL(fileURLWithPath: "/tmp//a.epub")))
	}
}

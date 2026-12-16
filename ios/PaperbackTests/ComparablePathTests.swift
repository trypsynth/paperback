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

final class CurrentContainerTests: XCTestCase {
	private let home = "/var/mobile/Containers/Data/Application/NEW-ID"

	/// Reinstalling gave the app a new folder, and the sample book in Documents was listed as missing under the old one.
	func testABookInAnEarlierFolderIsLookedForInThisOne() {
		XCTAssertEqual(
			AppViewModel.pathInCurrentContainer(
				"/var/mobile/Containers/Data/Application/OLD-ID/Documents/Alice.epub", home: home),
			"\(home)/Documents/Alice.epub")
	}

	func testABookAlreadyInThisFolderIsLeftAlone() {
		XCTAssertNil(AppViewModel.pathInCurrentContainer("\(home)/Documents/Alice.epub", home: home))
		XCTAssertNil(AppViewModel.pathInCurrentContainer("/private\(home)/Documents/Alice.epub", home: home))
	}

	func testABookOutsideAnyAppFolderIsLeftAlone() {
		XCTAssertNil(
			AppViewModel.pathInCurrentContainer(
				"/var/mobile/Library/Mobile Documents/com~apple~CloudDocs/Alice.epub", home: home))
	}
}

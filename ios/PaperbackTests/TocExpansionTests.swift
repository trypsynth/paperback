import XCTest

@testable import Paperback

final class TocExpansionTests: XCTestCase {
	private func toc(_ levels: Int32...) -> [TocEntry] {
		levels.enumerated().map {
			TocEntry(title: "Entry \($0.offset)", position: .init($0.offset * 10), level: $0.element)
		}
	}

	func testALoneTopLevelEntryStartsExpandedSoItsChaptersShow() {
		XCTAssertEqual([0], initiallyExpanded(at: 0, in: toc(0, 1, 2, 1)))
	}

	func testEntriesStayCollapsedWhenThereIsMoreThanOneAtTheTop() {
		XCTAssertEqual([], initiallyExpanded(at: 0, in: toc(0, 1, 0)))
	}

	func testTheActiveEntrysBranchStartsExpanded() {
		XCTAssertEqual([1, 2], initiallyExpanded(at: 3, in: toc(0, 0, 1, 2)))
	}
}

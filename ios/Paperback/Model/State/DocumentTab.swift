import Foundation

struct DocumentTab: Identifiable, Equatable {
	let id: UUID
	var title: String
	var url: URL
	var currentPosition: Int64 = 0
	var session: DocumentSession?
	var securityScopeURL: URL? = nil
	/// The version asked for, by its path in the book, until it has been read.
	var wantedVersion: String? = nil
	/// The versions that turned out not to be readable.
	var unreadableVersions: [String] = []

	init(title: String, url: URL, session: DocumentSession? = nil) {
		self.id = UUID()
		self.title = title
		self.url = url
		self.session = session
	}

	/// The version the book is read in, by its path in the book; nil when it has only one.
	var version: String? { session?.renditionFfi()?.path }

	/// The same tab, with its book not read again in between.
	static func == (lhs: DocumentTab, rhs: DocumentTab) -> Bool {
		lhs.id == rhs.id && lhs.session === rhs.session
	}
}

struct RecentDocument: Identifiable {
	let id: UUID
	var title: String
	var url: URL
	var isMissing: Bool
	var isOpen: Bool

	init(title: String, url: URL, isMissing: Bool = false, isOpen: Bool = false) {
		self.id = UUID()
		self.title = title
		self.url = url
		self.isMissing = isMissing
		self.isOpen = isOpen
	}
}

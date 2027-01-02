import UIKit

/// The versions of a book that holds more than one, such as a Bible with several translations, and reading on in another at the same passage.
extension AppViewModel {
	/// Empty for a book with only one.
	var versions: [Rendition] { activeSession?.renditionsFfi() ?? [] }

	/// The version asked for, while it is still being read, or else the one being read.
	var currentVersion: Rendition? {
		versions.first { $0.path == activeTab?.wantedVersion } ?? activeSession?.renditionFfi()
	}

	/// The versions the reader has stepping pass over in the active book.
	var passedOverVersions: [String] {
		_ = versionsRevision
		return activeDocPath.map { configManager.passedOverRenditions(path: $0) } ?? []
	}

	/// Whether every other version of the active book is passed over.
	func isOnlyVersionOn(_ version: Rendition) -> Bool {
		let passedOver = passedOverVersions
		return versions.filter { !passedOver.contains($0.path) }.map(\.path) == [version.path]
	}

	func setVersion(_ version: String, passedOver: Bool) {
		guard let path = activeDocPath else { return }
		let others = passedOverVersions.filter { $0 != version }
		configManager.passOverRenditions(path: path, renditions: passedOver ? others + [version] : others)
		configManager.flush()
		versionsRevision += 1
	}

	/// Reads the active book on in the next or previous version that can be read and isn't passed over, going round at the ends; nil when there is none.
	@discardableResult
	func stepVersion(forward: Bool) -> Rendition? {
		guard let tab = activeTab, let current = currentVersion else { return nil }
		let next = tab.session?.renditionBeside(
			from: current.path, skipped: passedOverVersions + tab.unreadableVersions, forward: forward)
		if let next { readVersion(next.path) }
		return next
	}

	/// Steps to another version and has VoiceOver say which, for a flick as it says a page turned to. False when the book has no other to step to.
	@discardableResult
	func stepVersionAloud(forward: Bool, isFlick: Bool = false) -> Bool {
		guard !versions.isEmpty else { return false }
		let next = stepVersion(forward: forward)
		// TRANSLATORS: Announced when stepping to the next or previous version of a book, such as another translation in a Bible, while it has no other version to go to
		let said = next?.label ?? t("No other versions.")
		if isFlick { UIAccessibility.post(notification: .pageScrolled, argument: said) } else { reading.announce(said) }
		return next != nil
	}

	/// Reads the active book on in `version`, and remembers it for the next time the book is opened.
	func readVersion(_ version: String) {
		guard let index = tabs.firstIndex(where: { $0.id == activeTabId }) else { return }
		if tabs[index].version == version {
			tabs[index].wantedVersion = nil
			chooseVersion(version, forBookAt: tabs[index].url.path(percentEncoded: false))
			return
		}
		tabs[index].wantedVersion = version
		readAgain()
	}

	func chooseVersion(_ version: String, forBookAt path: String) {
		configManager.chooseRendition(path: path, rendition: version)
		configManager.flush()
	}

	/// Stays with the version the book is read in, after `version` couldn't be read.
	func giveUpVersion(_ version: String, ofTab id: UUID) {
		guard let index = tabs.firstIndex(where: { $0.id == id }) else { return }
		tabs[index].wantedVersion = nil
		tabs[index].unreadableVersions.append(version)
		// TRANSLATORS: Announced when a version of a book, such as another translation in a Bible, turns out not to be readable, so the reader stays in the version they had
		if id == activeTabId { reading.announce(t("That version can't be read.")) }
	}
}

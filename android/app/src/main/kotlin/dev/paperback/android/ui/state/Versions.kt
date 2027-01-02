package dev.paperback.android.ui.state

import dev.paperback.android.saveSoon
import dev.paperback.android.t
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import uniffi.paperback.ConfigManagerFfi
import uniffi.paperback.Rendition

/** The versions of a book that holds more than one, such as a Bible with several translations, and reading the active book on in another at the same passage. */
class Versions(
	private val config: ConfigManagerFfi,
	private val activeTab: () -> DocumentTabState?,
	/** Changes the tab with a docKey, if it is still open. */
	private val update: (String, (DocumentTabState) -> DocumentTabState) -> Unit,
	/** Reads the tabs that want another version in it. */
	private val reread: () -> Unit,
	private val announcer: (String) -> Unit
) {
	private val _passageToLandOn = MutableStateFlow<Long?>(null)

	/** Where the reader is in the version just switched to, until Read has put TalkBack there. Kept here, as the list of versions covers Read while one is being read. */
	val passageToLandOn: StateFlow<Long?> = _passageToLandOn.asStateFlow()

	internal fun landOn(position: Long) {
		_passageToLandOn.value = position
	}

	fun landed() {
		_passageToLandOn.value = null
	}

	fun isOnlyOne(): Boolean = activeTab()?.versions.isNullOrEmpty()

	/** Reads on in [version], and remembers it for the next time the book is opened. */
	fun read(version: String) {
		val tab = activeTab() ?: return
		if (tab.version?.path == version) {
			update(tab.docKey) { it.copy(wantedVersion = null) }
			config.chooseRendition(tab.documentUri, version)
			config.saveSoon()
			return
		}
		update(tab.docKey) { it.copy(wantedVersion = version) }
		reread()
	}

	/** Reads on in the next or previous version that can be read and isn't turned off, going round at the ends; null when there is none. */
	fun step(forward: Boolean): Rendition? {
		val tab = activeTab() ?: return null
		val current = tab.currentVersion ?: return null
		val skipped = tab.passedOverVersions + tab.unreadableVersions
		val next = tab.session.renditionBeside(current.path, skipped, forward)
		if (next == null) {
			// TRANSLATORS: Announced when stepping to the next or previous version of a book, such as another translation in a Bible, while it has no other version to go to
			announcer(t("No other versions."))
			return null
		}
		read(next.path)
		return next
	}

	/** For a key, which has nothing on the screen whose change TalkBack would read. */
	fun stepAloud(forward: Boolean) {
		if (isOnlyOne()) return
		step(forward)?.let { announcer(it.label) }
	}

	/** Whether stepping stops at [version]. */
	fun setOn(version: String, on: Boolean) {
		val tab = activeTab() ?: return
		val others = tab.passedOverVersions - version
		val passedOver = if (on) others else others + version
		// With none left on, stepping would have nowhere to come back to.
		if (tab.versions.all { it.path in passedOver }) return
		config.passOverRenditions(tab.documentUri, passedOver)
		config.saveSoon()
		update(tab.docKey) { it.copy(passedOverVersions = passedOver) }
	}

	/** Stays with the version the book is read in, after [version] couldn't be read. */
	internal fun giveUp(docKey: String, version: String) {
		update(docKey) { it.copy(wantedVersion = null, unreadableVersions = it.unreadableVersions + version) }
		// TRANSLATORS: Announced when a version of a book, such as another translation in a Bible, turns out not to be readable, so the reader stays in the version they had
		if (activeTab()?.docKey == docKey) announcer(t("That version can't be read."))
	}

	/** An imported .paperback file can name the version its places are in. */
	internal fun followImport() {
		val tab = activeTab() ?: return
		val chosen = config.chosenRendition(tab.documentUri) ?: return
		if (chosen != tab.version?.path && tab.versions.any { it.path == chosen }) read(chosen)
	}
}

/** Whether [version] is the last one stepping stops at, which can't be turned off. */
fun DocumentTabState.isOnlyVersionOn(version: Rendition): Boolean =
	versions.filter { it.path !in passedOverVersions } == listOf(version)

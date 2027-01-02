package dev.paperback.android.ui.state

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.paperback.ConfigManagerFfi
import uniffi.paperback.DocumentSession
import uniffi.paperback.NoHandle
import uniffi.paperback.Rendition

private fun version(language: String) = Rendition("EPUB/$language.opf", language, language, null, emptyList(), null)

private val english = version("en")
private val dutch = version("nl")
private val german = version("de")
private val all = listOf(english, dutch, german)

private class VersionsConfig : ConfigManagerFfi(NoHandle) {
	var chosen: String? = null
	var passedOver = emptyList<String>()

	override fun chooseRendition(path: String, rendition: String) {
		chosen = rendition
	}

	override fun chosenRendition(path: String): String? = chosen

	override fun passOverRenditions(path: String, renditions: List<String>) {
		passedOver = renditions
	}

	override fun flush() {
		// Held in memory only, so there is nothing to write.
	}
}

/** Steps as the core does, which has tests of its own for it. */
private class VersionsSession : DocumentSession(NoHandle) {
	override fun renditionBeside(from: String, skipped: List<String>, forward: Boolean): Rendition? {
		val start = all.indexOfFirst { it.path == from }
		return (1 until all.size)
			.map { all[(start + if (forward) it else all.size - it) % all.size] }
			.firstOrNull { it.path !in skipped }
	}
}

class VersionsTest {
	private val config = VersionsConfig()
	private val said = mutableListOf<String>()
	private var rereads = 0
	private var tab = DocumentTabState(
		session = VersionsSession(),
		title = "The Mill",
		author = "",
		fileName = "mill.epub",
		lineCount = 3,
		toc = emptyList(),
		documentUri = "file:///mill.epub",
		docKey = "mill",
		versions = all,
		version = english
	)
	private val versions = Versions(
		config,
		activeTab = { tab },
		update = { docKey, change -> if (docKey == tab.docKey) tab = change(tab) },
		reread = { rereads++ },
		announcer = { said += it }
	)

	@Test
	fun `stepping goes round at both ends`() {
		assertEquals(german, versions.step(forward = false))
		assertEquals(english, versions.step(forward = true))
	}

	@Test
	fun `stepping quickly goes on from the version asked for, not the one still being read`() {
		versions.step(forward = true)
		versions.step(forward = true)
		assertEquals(german.path, tab.wantedVersion)
		assertEquals(german, tab.currentVersion)
		assertEquals(english, tab.version)
		assertEquals(2, rereads)
	}

	@Test
	fun `a version is remembered only once it has been read`() {
		versions.read(dutch.path)
		assertNull(config.chosen)
	}

	@Test
	fun `going back to the version still on screen drops the one asked for without reading anything`() {
		versions.read(dutch.path)
		versions.read(english.path)
		assertNull(tab.wantedVersion)
		assertEquals(english.path, config.chosen)
		assertEquals(1, rereads)
	}

	@Test
	fun `stepping passes over a version turned off, which can still be chosen`() {
		versions.setOn(dutch.path, on = false)
		assertEquals(listOf(dutch.path), config.passedOver)
		assertEquals(german, versions.step(forward = true))
		versions.read(dutch.path)
		assertEquals(dutch.path, tab.wantedVersion)
		versions.setOn(dutch.path, on = true)
		assertEquals(emptyList<String>(), config.passedOver)
	}

	@Test
	fun `the last version on stays on`() {
		versions.setOn(dutch.path, on = false)
		assertFalse(tab.isOnlyVersionOn(english))
		versions.setOn(german.path, on = false)
		assertTrue(tab.isOnlyVersionOn(english))
		versions.setOn(english.path, on = false)
		assertEquals(listOf(dutch.path, german.path), tab.passedOverVersions)
	}

	@Test
	fun `a version that can't be read is said and then passed over`() {
		versions.read(dutch.path)
		versions.giveUp(tab.docKey, dutch.path)
		assertEquals(listOf("That version can't be read."), said)
		assertEquals(english, tab.currentVersion)
		assertEquals(german, versions.step(forward = true))
	}

	@Test
	fun `a key says the version it went to, or that there is none`() {
		versions.stepAloud(forward = true)
		versions.setOn(english.path, on = false)
		versions.setOn(german.path, on = false)
		versions.stepAloud(forward = true)
		assertEquals(listOf("nl", "No other versions."), said)
	}

	@Test
	fun `a key does nothing in a book with one version`() {
		tab = tab.copy(versions = emptyList(), version = null)
		versions.stepAloud(forward = true)
		assertEquals(emptyList<String>(), said)
		assertEquals(0, rereads)
	}

	@Test
	fun `imported settings bring their version along, if the book has it`() {
		config.chosen = "EPUB/gone.opf"
		versions.followImport()
		assertNull(tab.wantedVersion)
		config.chosen = german.path
		versions.followImport()
		assertEquals(german.path, tab.wantedVersion)
	}
}

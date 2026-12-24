package dev.paperback.android.ui.state

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.paperback.ConfigManagerFfi
import uniffi.paperback.MathForm
import uniffi.paperback.NoHandle
import uniffi.paperback.PageLayout

private class FindPlaybackConfig : ConfigManagerFfi(NoHandle) {
	val booleans = mutableMapOf<String, Boolean>()

	override fun getAppBool(key: String, defaultValue: Boolean): Boolean = booleans[key] ?: defaultValue

	override fun getAppInt(key: String, defaultValue: Int): Int = defaultValue

	override fun getPageLayout(): PageLayout = PageLayout.AUTOMATIC

	override fun getMathForm(): MathForm = MathForm.ASCII_MATH

	override fun setAppBool(key: String, value: Boolean) {
		booleans[key] = value
	}

	override fun flush() {
		// Held in memory only, so there is nothing to write.
	}
}

class FindPlaybackSettingTest {
	@Test
	fun `new readers stop after search matches by default`() {
		assertTrue(ReaderSettings(FindPlaybackConfig()).stopAfterFindMatch.state.value)
	}

	@Test
	fun `continuous reading is stored and restored on the next launch`() {
		val config = FindPlaybackConfig()
		val settings = ReaderSettings(config)
		settings.stopAfterFindMatch.set(false)
		assertFalse(settings.stopAfterFindMatch.state.value)
		assertEquals(false, config.booleans["tts_stop_after_find_match"])
		assertFalse(ReaderSettings(config).stopAfterFindMatch.state.value)

		settings.stopAfterFindMatch.set(true)
		assertTrue(ReaderSettings(config).stopAfterFindMatch.state.value)
	}
}

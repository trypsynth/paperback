package dev.paperback.android.tts

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Test

class AudioCacheKeyTest {
	@Test
	fun `each version of a book keeps its own recordings`() {
		val english = audioCacheKey("mill", "EPUB/en.opf")
		assertNotEquals(english, audioCacheKey("mill", "EPUB/nl.opf"))
		assertFalse("It names a file", '/' in english)
	}

	@Test
	fun `a book with one version keeps the name it had`() {
		assertEquals("mill", audioCacheKey("mill", null))
	}
}

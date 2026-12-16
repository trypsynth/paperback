package dev.paperback.android.ui.components

import androidx.compose.ui.graphics.Color
import dev.paperback.android.theme.PaperDark
import dev.paperback.android.theme.PaperLight
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class PageColorsTest {
	@Test
	fun `the light theme gets black text on white`() {
		assertEquals(PageColors(text = Color.Black, background = Color.White), highContrastColors(darkTheme = false))
	}

	@Test
	fun `the dark theme gets white text on black`() {
		assertEquals(PageColors(text = Color.White, background = Color.Black), highContrastColors(darkTheme = true))
	}

	@Test
	fun `high contrast wins over paper page`() {
		assertEquals(highContrastColors(darkTheme = false), pageColors(highContrast = true, paperPage = true, darkTheme = false))
	}

	@Test
	fun `paper page follows the theme`() {
		assertEquals(PageColors(text = PaperLight.text, background = PaperLight.page), pageColors(highContrast = false, paperPage = true, darkTheme = false))
		assertEquals(PageColors(text = PaperDark.text, background = PaperDark.page), pageColors(highContrast = false, paperPage = true, darkTheme = true))
	}

	@Test
	fun `with neither the theme's colors stay`() {
		assertNull(pageColors(highContrast = false, paperPage = false, darkTheme = true))
	}
}

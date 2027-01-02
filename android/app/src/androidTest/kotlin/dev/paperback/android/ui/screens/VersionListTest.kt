package dev.paperback.android.ui.screens

import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import uniffi.paperback.Rendition

class VersionListTest {
	@get:Rule
	val compose = createComposeRule()

	private fun version(label: String) = Rendition("EPUB/$label.opf", label, null, null, emptyList(), null)

	private val english = version("English")
	private val dutch = version("Nederlands")
	private val german = version("Deutsch")
	private val chosen = mutableListOf<Rendition>()
	private val turned = mutableListOf<Pair<Rendition, Boolean>>()

	private fun list(on: List<Rendition>) = compose.setContent {
		VersionList(
			versions = listOf(english, dutch, german),
			current = english,
			isOn = { it in on },
			isOnlyOn = { on == listOf(it) },
			onChoose = { chosen += it },
			onTurn = { version, isOn -> turned += version to isOn },
			onDismiss = {}
		)
	}

	@Test
	fun theVersionBeingReadIsSelectedAndAnotherCanBeChosen() {
		list(on = listOf(english, german))
		compose.onNodeWithText("English").assertIsSelected()
		compose.onNodeWithText("Nederlands").assertIsNotSelected().performClick()
		assertEquals(listOf(dutch), chosen)
	}

	@Test
	fun editingTurnsVersionsOffAndBackOn() {
		list(on = listOf(english, german))
		compose.onNodeWithText("Edit").performClick()
		compose.onNodeWithText("English").assertIsOn().performClick()
		compose.onNodeWithText("Nederlands").assertIsOff().performClick()
		assertEquals(listOf(english to false, dutch to true), turned)
		compose.onNodeWithText("Done").performClick()
		compose.onNodeWithText("English").assertIsSelected()
	}

	@Test
	fun theLastVersionOnCantBeTurnedOff() {
		list(on = listOf(german))
		compose.onNodeWithText("Edit").performClick()
		compose.onNodeWithText("Deutsch").assertIsOn().assertIsNotEnabled()
	}
}

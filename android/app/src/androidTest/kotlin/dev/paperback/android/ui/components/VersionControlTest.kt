package dev.paperback.android.ui.components

import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performSemanticsAction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

class VersionControlTest {
	@get:Rule
	val compose = createComposeRule()

	@Test
	fun aSwipeStepsEitherWayAndADoubleTapOpensTheList() {
		val steps = mutableListOf<Boolean>()
		var opened = 0
		compose.setContent { VersionControl("Nederlands", onStep = { steps += it }, onOpenList = { opened++ }) }
		val control = compose.onNodeWithContentDescription("Version")
		control.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Nederlands"))
		control.performSemanticsAction(SemanticsActions.SetProgress) { assertTrue(it(100f)) }
		control.performSemanticsAction(SemanticsActions.SetProgress) { assertTrue(it(0f)) }
		control.performSemanticsAction(SemanticsActions.OnClick)
		assertEquals(listOf(true, false), steps)
		assertEquals(1, opened)
	}
}

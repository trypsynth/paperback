package dev.paperback.android.ui.components

import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.unit.dp
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

/** An instrumented test because the semantics tree TalkBack reads only exists once the pane is composed. */
class ReadAloudPaneTest {
	@get:Rule
	val compose = createComposeRule()

	private fun pane(percent: Int? = 42, audioTime: String? = null, onStep: (Int) -> Unit = {}) {
		compose.setContent {
			ReadAloudPane(
				chapterTitle = "Chapter 3",
				segmentText = "Down the rabbit hole.",
				readability = ReadabilityStyle(MaterialTheme.typography.bodyLarge, 4.dp, Color.Unspecified),
				progressPercent = percent,
				audioTime = audioTime,
				onSeekPercent = {},
				onStepPercent = onStep,
				chapterProgress = null,
				canShowChapterProgress = false,
				onToggleChapterProgress = {},
				sleepTimerRemaining = null,
				onCancelSleepTimer = {}
			)
		}
	}

	@Test
	fun theChapterIsTheScreensHeading() {
		pane()
		compose.onNodeWithText("Chapter 3").assert(SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading))
	}

	@Test
	fun theSliderSaysItsNameOnceAndItsPercent() {
		pane(audioTime = "1:02 of 3:00")
		compose
			.onNodeWithContentDescription("Book progress")
			.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "42%, 1:02 of 3:00"))
			.assert(SemanticsMatcher.keyNotDefined(SemanticsProperties.Text))
	}

	@Test
	fun aSwipeStepsOnePercentWhicheverWayItGoes() {
		val steps = mutableListOf<Int>()
		pane(onStep = { steps.add(it) })
		val slider = compose.onNodeWithContentDescription("Book progress")
		slider.performSemanticsAction(SemanticsActions.SetProgress) { assertTrue(it(43f)) }
		slider.performSemanticsAction(SemanticsActions.SetProgress) { assertTrue(it(30f)) }
		assertEquals(listOf(1, -1), steps)
	}

	@Test
	fun withoutAShareThereIsNoSlider() {
		pane(percent = null, audioTime = "4:10")
		compose.onNodeWithContentDescription("Book progress").assertDoesNotExist()
		compose.onNodeWithText("4:10").assertExists()
	}
}

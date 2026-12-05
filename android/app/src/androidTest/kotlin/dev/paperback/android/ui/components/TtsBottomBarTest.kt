package dev.paperback.android.ui.components

import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performSemanticsAction
import dev.paperback.android.ui.state.NavUnit
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import uniffi.paperback.SegmentTypeFfi

/** An instrumented test because the semantics tree TalkBack reads only exists once the bar is composed. */
class TtsBottomBarTest {
	@get:Rule
	val compose = createComposeRule()

	private val paragraph = NavUnit.Segment(SegmentTypeFfi.PARAGRAPH)

	private fun bar(
		hidePrevNextButtons: Boolean = false,
		isSpeaking: Boolean = false,
		speechRatePercent: Int? = 50,
		onPrev: () -> Unit = {},
		onNext: () -> Unit = {},
		onPlayPause: () -> Unit = {},
		onSpeechRateChange: (Int) -> Unit = {},
		audioSpeed: Float? = null,
		onAudioSpeedChange: (Float) -> Unit = {},
		swipeUpMovesForward: Boolean = true
	) {
		compose.setContent {
			TtsBottomBar(
				isSpeaking = isSpeaking,
				onPlayPause = onPlayPause,
				onPrev = onPrev,
				onNext = onNext,
				onPrevButton = {},
				onNextButton = {},
				currentUnit = paragraph,
				navUnits = listOf(paragraph, NavUnit.Segment(SegmentTypeFfi.LINE)),
				onNavUnitChange = {},
				speechRatePercent = speechRatePercent,
				onSpeechRateChange = onSpeechRateChange,
				audioSpeed = audioSpeed,
				onAudioSpeedChange = onAudioSpeedChange,
				swipeUpMovesForward = swipeUpMovesForward,
				hidePrevNextButtons = hidePrevNextButtons
			)
		}
	}

	@Test
	fun theBarOffersPreviousAndNextUntilAskedNotTo() {
		bar()
		compose.onNodeWithContentDescription("Previous Paragraph").assertExists()
		compose.onNodeWithContentDescription("Next Paragraph").assertExists()
	}

	@Test
	fun theRateControlIsLeftOutWhenTheEngineFollowsTheSystemRate() {
		bar(speechRatePercent = null)
		compose.onNodeWithContentDescription("Speech Rate").assertDoesNotExist()
	}

	@Test
	fun hidingThePreviousAndNextButtonsTakesThemOutOfTheSwipeOrder() {
		bar(hidePrevNextButtons = true)
		compose.onNodeWithContentDescription("Previous Paragraph").assertDoesNotExist()
		compose.onNodeWithContentDescription("Next Paragraph").assertDoesNotExist()
	}

	/** Losing play would leave a TalkBack user no way to start the book at all. */
	@Test
	fun hidingThePreviousAndNextButtonsLeavesPlayReachable() {
		bar(hidePrevNextButtons = true)
		compose.onNodeWithContentDescription("Play").assertExists().assertIsDisplayed()
	}

	@Test
	fun playAndPauseReadAsWhicheverTheButtonWillDo() {
		bar(isSpeaking = false)
		compose.onNodeWithContentDescription("Play").assertExists()
		compose.onNodeWithContentDescription("Pause").assertDoesNotExist()
	}

	@Test
	fun theBarReadsAsPauseWhileItIsSpeaking() {
		bar(isSpeaking = true)
		compose.onNodeWithContentDescription("Pause").assertExists()
		compose.onNodeWithContentDescription("Play").assertDoesNotExist()
	}

	/** This gesture is what makes hiding the previous and next buttons safe. */
	@Test
	fun swipingOnPlayMovesByTheCurrentUnit() {
		var forward = 0
		var back = 0
		bar(onNext = { forward++ }, onPrev = { back++ }, hidePrevNextButtons = true)

		val play = compose.onNodeWithContentDescription("Play")
		play.performSemanticsAction(SemanticsActions.SetProgress) { assertTrue(it(10000f)) }
		assertEquals("swiping up moved forward", 1, forward)
		play.performSemanticsAction(SemanticsActions.SetProgress) { assertTrue(it(0f)) }
		assertEquals("swiping down moved back", 1, back)
	}

	@Test
	fun theSeekDirectionFollowsTheSwipeUpSetting() {
		var forward = 0
		var back = 0
		bar(onNext = { forward++ }, onPrev = { back++ }, swipeUpMovesForward = false)

		val play = compose.onNodeWithContentDescription("Play")
		play.performSemanticsAction(SemanticsActions.SetProgress) { assertTrue(it(10000f)) }
		assertEquals("swiping up moved back", 1, back)
		play.performSemanticsAction(SemanticsActions.SetProgress) { assertTrue(it(0f)) }
		assertEquals("swiping down moved forward", 1, forward)
	}

	@Test
	fun theSpeechRateReadsItsCurrentValue() {
		bar(speechRatePercent = 65)
		compose
			.onNodeWithContentDescription("Speech Rate")
			.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "65%"))
	}

	/** Stepping by one, not jumping to where the gesture landed, lets the rate be settled on exactly. */
	@Test
	fun swipingTheSpeechRateStepsItUpAndDown() {
		val asked = mutableListOf<Int>()
		bar(speechRatePercent = 50, onSpeechRateChange = { asked.add(it) })

		val rate = compose.onNodeWithContentDescription("Speech Rate")
		rate.performSemanticsAction(SemanticsActions.SetProgress) { assertTrue(it(10000f)) }
		rate.performSemanticsAction(SemanticsActions.SetProgress) { assertTrue(it(0f)) }
		assertEquals(listOf(51, 49), asked)
	}

	/** A recording's speed takes the chip, since the voice's rate does nothing to it. */
	@Test
	fun aBookWithARecordingGetsItsSpeedInPlaceOfTheVoicesRate() {
		val asked = mutableListOf<Float>()
		bar(audioSpeed = 2.5f, onAudioSpeedChange = { asked.add(it) })
		compose.onNodeWithContentDescription("Speech Rate").assertDoesNotExist()
		val speed = compose.onNodeWithContentDescription("Audio Speed")
		speed.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "2.5x"))
		speed.performSemanticsAction(SemanticsActions.SetProgress) { assertTrue(it(10000f)) }
		speed.performSemanticsAction(SemanticsActions.SetProgress) { assertTrue(it(0f)) }
		assertEquals(listOf(2.6f, 2.4f), asked)
	}

	/** As plain buttons TalkBack wouldn't offer the swipe at all. */
	@Test
	fun theAdjustableControlsReportThemselvesAsRanges() {
		bar()
		for (label in listOf("Navigation unit", "Speech Rate", "Play")) {
			compose.onNodeWithContentDescription(label).assert(
				SemanticsMatcher.keyIsDefined(SemanticsProperties.ProgressBarRangeInfo)
			)
		}
	}

	@Test
	fun theNavigationUnitReadsTheUnitItIsOn() {
		bar()
		compose
			.onNodeWithContentDescription("Navigation unit")
			.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Paragraph"))
	}
}

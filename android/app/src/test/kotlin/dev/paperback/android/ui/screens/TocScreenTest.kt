package dev.paperback.android.ui.screens

import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import dev.paperback.android.ui.state.DocumentTabState
import dev.paperback.android.ui.state.MainScreenUiState
import dev.paperback.android.ui.state.MainScreenViewModel
import dev.paperback.android.ui.state.ReadingController
import dev.paperback.android.ui.state.TocState
import kotlinx.coroutines.flow.MutableStateFlow
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.mockito.Mockito.doAnswer
import org.mockito.Mockito.mock
import org.mockito.Mockito.verify
import org.mockito.Mockito.`when`
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import uniffi.paperback.DocumentSession
import uniffi.paperback.TocEntry

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class TocScreenTest {
	@get:Rule
	val compose = createComposeRule()

	private val chapters = listOf(
		TocEntry("Book", 0, 0),
		TocEntry("Part One", 10, 1),
		TocEntry("Chapter One", 20, 2),
		TocEntry("Chapter Two", 30, 2)
	)
	private val reading = mock(ReadingController::class.java)
	private var dismissed = false

	private fun screen(entries: List<TocEntry> = chapters, position: Long = 0) {
		val tab = DocumentTabState(
			session = mock(DocumentSession::class.java),
			title = "Book",
			author = "",
			fileName = "book.fb2.zip",
			lineCount = 4,
			toc = entries,
			documentUri = "file:///book.fb2.zip",
			docKey = "book"
		)
		val viewModel = mock(MainScreenViewModel::class.java)
		val toc = TocState()
		`when`(viewModel.uiState).thenReturn(MutableStateFlow(MainScreenUiState.Success(listOf(tab), 0)))
		`when`(viewModel.toc).thenReturn(toc)
		`when`(viewModel.reading).thenReturn(reading)
		doAnswer { toc.pointAt(entries, position) }.`when`(viewModel).prepareToc()
		compose.setContent {
			MaterialTheme {
				TocScreen(viewModel = viewModel, onDismiss = { dismissed = true })
			}
		}
	}

	@Test
	fun openingAtTheBookTitleShowsNestedChapters() {
		screen()
		compose.onNodeWithContentDescription("Chapter One, Level 3").assertIsDisplayed()
		compose.onNodeWithContentDescription("Chapter Two, Level 3").assertIsDisplayed()
	}

	@Test
	fun selectingAChapterNavigatesToItsPositionAndReturnsToTheReader() {
		screen()
		compose.onNodeWithContentDescription("Chapter Two, Level 3").performClick()
		verify(reading).updateTtsPosition(30)
		assertTrue(dismissed)
	}

	@Test
	fun theCurrentChapterIsSelected() {
		screen(position = 25)
		compose.onNodeWithContentDescription("Chapter One, Level 3").assert(
			SemanticsMatcher.expectValue(SemanticsProperties.Selected, true)
		)
	}

	@Test
	fun expandingAndCollapsingRemainsAvailableToTalkBack() {
		screen()
		val part = compose.onNodeWithContentDescription("Part One, Level 2")
		val collapse = part.fetchSemanticsNode().config[SemanticsActions.CustomActions].single()
		compose.runOnIdle { assertTrue(collapse.action()) }
		compose.onNodeWithContentDescription("Chapter One, Level 3").assertDoesNotExist()
		val expand = part.fetchSemanticsNode().config[SemanticsActions.CustomActions].single()
		compose.runOnIdle { assertTrue(expand.action()) }
		compose.onNodeWithContentDescription("Chapter One, Level 3").assertIsDisplayed()
	}

	@Test
	fun anEmptyContentsExplainsWhyThereAreNoChapters() {
		screen(entries = emptyList())
		compose.onNodeWithText("No table of contents.").assertIsDisplayed()
	}
}

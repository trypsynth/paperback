package dev.paperback.android.ui.components

import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.test.assertHasClickAction
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import dev.paperback.android.Translations
import dev.paperback.android.ui.state.DocumentTabState
import dev.paperback.android.ui.state.MainScreenUiState
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.mockito.Mockito.mock
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import uniffi.paperback.DocumentSession

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class MainScreenTopBarTest {
	@get:Rule
	val compose = createComposeRule()

	@After
	fun clearTranslations() {
		Translations.map = emptyMap()
	}

	private fun bar(isTextMode: Boolean, hasDocument: Boolean = true, onTocOpen: () -> Unit = {}) {
		val state = if (hasDocument) {
			val tab = DocumentTabState(
				session = mock(DocumentSession::class.java),
				title = "Book",
				author = "",
				fileName = "book.fb2.zip",
				lineCount = 1,
				toc = emptyList(),
				documentUri = "file:///book.fb2.zip",
				docKey = "book"
			)
			MainScreenUiState.Success(listOf(tab), 0)
		} else {
			MainScreenUiState.Idle
		}
		compose.setContent {
			MaterialTheme {
				MainScreenTopBar(
					state = state,
					isTextMode = isTextMode,
					isSpeaking = false,
					onOpenBook = {},
					onTocOpen = onTocOpen,
					onTabSelect = {},
					onTabClose = {},
					onCloseAll = {},
					onTextModeChange = {},
					onTogglePlayPause = {},
					onRecentsOpen = {},
					onGoToOpen = {},
					onFindOpen = {},
					onDocumentInfoOpen = {},
					onSettingsOpen = {},
					onSleepTimerOpen = {},
					onElementsOpen = {},
					onExportDocumentOpen = {},
					onExportSettings = {},
					onImportSettings = {},
					onOpenFromUrl = {},
					onHelpOpen = {}
				)
			}
		}
	}

	private fun opensContentsDirectly(isTextMode: Boolean) {
		var opened = 0
		bar(isTextMode, onTocOpen = { opened++ })
		compose.onNodeWithText("Table of Contents").assertIsDisplayed().assertHasClickAction().performClick()
		assertEquals(1, opened)
	}

	@Test
	fun contentsIsDirectlyReachableWhileReading() {
		opensContentsDirectly(isTextMode = true)
	}

	@Test
	fun contentsIsDirectlyReachableWhileListening() {
		opensContentsDirectly(isTextMode = false)
	}

	@Test
	fun contentsIsAbsentWithoutAnOpenDocument() {
		bar(isTextMode = false, hasDocument = false)
		compose.onNodeWithText("Table of Contents").assertDoesNotExist()
	}

	@Test
	fun contentsUsesTheActiveTranslation() {
		Translations.map = mapOf("Table of Contents" to "Оглавление")
		bar(isTextMode = false)
		compose.onNodeWithText("Оглавление").assertIsDisplayed().assertHasClickAction()
	}
}

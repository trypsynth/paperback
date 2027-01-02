package dev.paperback.android.ui.screens

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import dev.paperback.android.ui.state.BrailleForm
import dev.paperback.android.ui.state.problem
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Rule
import org.junit.Test
import uniffi.paperback.BookDetail
import uniffi.paperback.BookDetails
import uniffi.paperback.BrailleExportChoices
import uniffi.paperback.BrailleFormat
import uniffi.paperback.BrailleTableFfi
import uniffi.paperback.DocumentSession
import uniffi.paperback.NoHandle

private val TABLES = listOf(
	BrailleTableFfi("en-ueb-g2.ctb", "Unified English contracted braille"),
	BrailleTableFfi("fr-bfu-g2.ctb", "French contracted braille")
)

class BrailleExportFormTest {
	@get:Rule
	val compose = createComposeRule()

	private var form by mutableStateOf(
		BrailleForm(
			BrailleFormat.BRF,
			DocumentSession(NoHandle),
			"mill",
			TABLES,
			BrailleExportChoices("en-ueb-g2.ctb", 40u, 25u, BookDetails("The Mill", "A. Miller", "", "", true))
		)
	)

	private fun show() = compose.setContent {
		BrailleExportForm(
			form = form,
			isExporting = false,
			onEdit = { change -> form = change(form) },
			onOpenCodes = {},
			onExport = { form.problem { BookDetail.COPYRIGHT_DATE } },
			onDismiss = {}
		)
	}

	private fun hasError(message: String) = SemanticsMatcher.expectValue(SemanticsProperties.Error, message)

	@Test
	fun aSizeOutOfRangeIsExplainedOnItsFieldWhichTakesFocus() {
		show()
		compose.onNodeWithText("Cells per line").performTextReplacement("400")
		compose.onNodeWithText("Export").performClick()
		compose.onNodeWithText("Cells per line").assertIsFocused().assert(hasError("Enter a number from 10 to 100."))
		compose.onNodeWithText("Cells per line").performTextReplacement("32")
		compose.onNodeWithText("Cells per line").assert(SemanticsMatcher.keyNotDefined(SemanticsProperties.Error))
		assertEquals("32", form.cells)
	}

	@Test
	fun anEBrailleBookAsksForItsDetails() {
		form = form.copy(format = BrailleFormat.EBRAILLE)
		show()
		compose.onNodeWithText("Export").performScrollTo().performClick()
		compose
			.onNodeWithText("Copyright year or date")
			.assertIsFocused()
			.assert(hasError("Enter the book's copyright date as a year, like 2004, or a date, like 2004-10-31."))
			.performTextInput("2004")
		compose.onNodeWithText("This is the whole book").performScrollTo().performClick()
		assertEquals("2004", form.choices.details.copyrightDate)
		assertFalse(form.choices.details.isComplete)
	}

	@Test
	fun aCodeCanBeSearchedForAndChosen() {
		val chosen = mutableListOf<String>()
		compose.setContent { BrailleCodeList(TABLES, "en-ueb-g2.ctb", { chosen += it.fileName }, {}) }
		compose.onNodeWithText("Unified English contracted braille").assertIsSelected()
		compose.onNodeWithText("Search").performTextInput("french")
		compose.onNodeWithText("Unified English contracted braille").assertDoesNotExist()
		compose.onNodeWithText("French contracted braille").performClick()
		assertEquals(listOf("fr-bfu-g2.ctb"), chosen)
		compose.onNodeWithText("Search").performTextReplacement("klingon")
		compose.onNodeWithText("No braille codes found.").assertIsDisplayed()
	}
}

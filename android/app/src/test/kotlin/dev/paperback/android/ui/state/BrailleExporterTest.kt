package dev.paperback.android.ui.state

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import uniffi.paperback.BookDetail
import uniffi.paperback.BookDetails
import uniffi.paperback.BrailleExportChoices
import uniffi.paperback.BrailleFormat
import uniffi.paperback.BrailleTableFfi
import uniffi.paperback.DocumentSession
import uniffi.paperback.NoHandle

private val tables = listOf(
	BrailleTableFfi("en-ueb-g2.ctb", "Unified English contracted braille"),
	BrailleTableFfi("en-ueb-g1.ctb", "Unified English uncontracted braille"),
	BrailleTableFfi("fr-bfu-g2.ctb", "French contracted braille")
)

private fun form(format: BrailleFormat) = BrailleForm(
	format = format,
	session = DocumentSession(NoHandle),
	documentName = "mill",
	tables = tables,
	choices = BrailleExportChoices("en-ueb-g1.ctb", 40u, 25u, BookDetails("The Mill", "", "", "", true))
)

class BrailleExporterTest {
	private val brf = form(BrailleFormat.BRF)

	@Test
	fun `each format has its own extension`() {
		assertEquals("mill.brf", brf.fileName)
		assertEquals("mill.ebrl", form(BrailleFormat.EBRAILLE).fileName)
	}

	@Test
	fun `a size that isn't a number in range stops the export at its field`() {
		assertNull(brf.problem { null })
		for (typed in listOf("", "9", "101", "4x", "99999999999")) {
			assertEquals(BrailleField.CELLS, brf.copy(cells = typed).problem { null })
		}
		assertEquals(BrailleField.LINES, brf.copy(lines = "4").problem { null })
		assertNull(brf.copy(cells = "10", lines = "100").problem { null })
	}

	@Test
	fun `the sizes typed are the ones exported`() {
		val choices = brf.copy(cells = "32", lines = "28").filledIn()
		assertEquals(32u, choices.cellsPerLine)
		assertEquals(28u, choices.linesPerPage)
	}

	@Test
	fun `a missing detail stops only an eBraille book`() {
		val missing = { _: BrailleForm -> BookDetail.COPYRIGHT_DATE }
		assertEquals(BrailleField.COPYRIGHT_DATE, form(BrailleFormat.EBRAILLE).problem(missing))
		assertNull(brf.problem(missing))
	}

	@Test
	fun `a code is found by words of its name in any order`() {
		assertEquals(tables, matchingTables(tables, " "))
		assertEquals(tables.take(2), matchingTables(tables, "braille ENGLISH"))
		assertEquals(listOf(tables[2]), matchingTables(tables, "fr contr"))
		assertEquals(emptyList<BrailleTableFfi>(), matchingTables(tables, "german"))
	}

	@Test
	fun `a book that keeps its own braille shows no code`() {
		assertEquals("Unified English uncontracted braille", brf.tableLabel)
		assertNull(brf.copy(tables = emptyList()).tableLabel)
	}
}

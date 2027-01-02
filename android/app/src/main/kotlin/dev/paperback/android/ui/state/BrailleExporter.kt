package dev.paperback.android.ui.state

import android.content.Context
import android.net.Uri
import dev.paperback.android.saveSoon
import dev.paperback.android.t
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.paperback.BookDetail
import uniffi.paperback.BrailleExport
import uniffi.paperback.BrailleExportChoices
import uniffi.paperback.BrailleFormat
import uniffi.paperback.BrailleTableFfi
import uniffi.paperback.ConfigManagerFfi
import uniffi.paperback.DocumentException
import uniffi.paperback.DocumentSession
import uniffi.paperback.brailleExportTables
import uniffi.paperback.missingBookDetail
import java.io.IOException

val CELLS_PER_LINE = 10..100
val LINES_PER_PAGE = 5..100

/** The fields of the screen a reader can be sent back to. */
enum class BrailleField { CELLS, LINES, TITLE, AUTHOR, COPYRIGHT_DATE, PRODUCER }

/** What is typed on the screen for exporting [session] to braille. Sizes are text, as they pass through being empty on the way to another number. */
data class BrailleForm(
	val format: BrailleFormat,
	val session: DocumentSession,
	val documentName: String,
	/** Empty when the document is in braille already and keeps it. */
	val tables: List<BrailleTableFfi>,
	val choices: BrailleExportChoices,
	val cells: String = choices.cellsPerLine.toString(),
	val lines: String = choices.linesPerPage.toString()
) {
	val fileName: String get() = "$documentName.${format.fileExtension()}"

	val tableLabel: String? get() = tables.find { it.fileName == choices.table }?.label

	/** The choices with the sizes typed, which [problem] has looked at. */
	fun filledIn(): BrailleExportChoices = choices.copy(
		cellsPerLine = cells.toUIntOrNull() ?: choices.cellsPerLine,
		linesPerPage = lines.toUIntOrNull() ?: choices.linesPerPage
	)
}

fun BrailleFormat.fileExtension(): String = when (this) {
	BrailleFormat.BRF -> "brf"
	BrailleFormat.EBRAILLE -> "ebrl"
}

/** The first field that stops the export. [missingDetail] is core's check of the details eBraille requires. */
fun BrailleForm.problem(missingDetail: (BrailleForm) -> BookDetail?): BrailleField? = when (format) {
	BrailleFormat.BRF -> when {
		cells.toIntOrNull() !in CELLS_PER_LINE -> BrailleField.CELLS
		lines.toIntOrNull() !in LINES_PER_PAGE -> BrailleField.LINES
		else -> null
	}
	BrailleFormat.EBRAILLE -> when (missingDetail(this)) {
		BookDetail.TITLE -> BrailleField.TITLE
		BookDetail.AUTHOR -> BrailleField.AUTHOR
		BookDetail.COPYRIGHT_DATE -> BrailleField.COPYRIGHT_DATE
		BookDetail.PRODUCER -> BrailleField.PRODUCER
		null -> null
	}
}

/** Those of [tables] whose names have every word of [query] in them, in any order. */
fun matchingTables(tables: List<BrailleTableFfi>, query: String): List<BrailleTableFfi> {
	val words = query.split(' ').filter { it.isNotBlank() }
	return tables.filter { table -> words.all { table.label.contains(it, ignoreCase = true) } }
}

/** How far an export has come. */
sealed interface BrailleProgress {
	data object Asking : BrailleProgress

	data object Translating : BrailleProgress

	/** The code has no braille for much of the document, so the reader is asked before it is saved. */
	class WrongTable(val file: ByteArray) : BrailleProgress

	class Translated(val file: ByteArray) : BrailleProgress

	/** The system's screen for choosing where to save is open. */
	class Saving(val file: ByteArray) : BrailleProgress
}

/** Exports a document to braille: the choices made on its screen, and the file while it is made and saved. */
class BrailleExporter(
	private val config: ConfigManagerFfi,
	private val scope: CoroutineScope,
	private val activeTab: () -> DocumentTabState?,
	/** Shows the screen. */
	private val show: () -> Unit,
	private val announcer: (String) -> Unit
) {
	private val _form = MutableStateFlow<BrailleForm?>(null)

	/** Null once the file is saved, or when Android has restored the screen without the rest of the app. */
	val form: StateFlow<BrailleForm?> = _form.asStateFlow()

	private val _progress = MutableStateFlow<BrailleProgress>(BrailleProgress.Asking)
	val progress: StateFlow<BrailleProgress> = _progress.asStateFlow()

	private var job: Job? = null

	fun open(format: BrailleFormat) {
		val tab = activeTab() ?: return
		job?.cancel()
		job = scope.launch {
			_form.value = withContext(Dispatchers.IO) {
				BrailleForm(
					format = format,
					session = tab.session,
					documentName = tab.fileName.substringBeforeLast("."),
					tables = if (tab.session.asksForBrailleTable(format)) brailleExportTables(format) else emptyList(),
					choices = config.brailleExportChoices(format, tab.session)
				)
			}
			_progress.value = BrailleProgress.Asking
			show()
		}
	}

	fun edit(change: (BrailleForm) -> BrailleForm) = _form.update { it?.let(change) }

	/** Starts the export, unless a field stops it, which is returned. */
	fun export(): BrailleField? {
		val form = _form.value ?: return null
		if (_progress.value != BrailleProgress.Asking) return null
		form.problem { missingBookDetail(it.choices.details) }?.let { return it }
		_progress.value = BrailleProgress.Translating
		// TRANSLATORS: Announced while a document is being exported to braille, which can take a few seconds
		announcer(t("Exporting..."))
		job = scope.launch {
			val exported = withContext(Dispatchers.Default) { translate(form) }
			_progress.value = when {
				exported == null -> BrailleProgress.Asking
				exported.isWrongTable -> BrailleProgress.WrongTable(exported.bytes)
				else -> BrailleProgress.Translated(exported.bytes)
			}
			if (exported == null) announcer(t("Failed to export document"))
		}
		return null
	}

	private fun translate(form: BrailleForm): BrailleExport? = try {
		val choices = form.filledIn()
		config.rememberBrailleExport(form.format, choices, form.session)
		config.saveSoon()
		form.session.exportBrailleFfi(form.format, choices)
	} catch (_: DocumentException) {
		null
	}

	/** Answers whether to export with a code that lacks braille for much of the document. */
	fun acceptTable(accepted: Boolean) {
		val asked = _progress.value as? BrailleProgress.WrongTable ?: return
		_progress.value = if (accepted) BrailleProgress.Translated(asked.file) else BrailleProgress.Asking
	}

	/** Called as the system's screen opens, so that turning the phone doesn't open another. */
	fun choosingWhereToSave() {
		val translated = _progress.value as? BrailleProgress.Translated ?: return
		_progress.value = BrailleProgress.Saving(translated.file)
	}

	/** Goes back to the choices when the reader didn't pick a place. */
	fun cancelSaving() {
		_progress.value = BrailleProgress.Asking
	}

	/** Leaves the screen once the file is there; otherwise the choices stay, to try again. */
	suspend fun save(context: Context, destination: Uri): Boolean {
		val file = (_progress.value as? BrailleProgress.Saving)?.file
		val isSaved = file != null && withContext(Dispatchers.IO) { write(context, destination, file) }
		_progress.value = BrailleProgress.Asking
		if (isSaved) _form.value = null
		return isSaved
	}

	private fun write(context: Context, destination: Uri, file: ByteArray): Boolean = try {
		context.contentResolver.openOutputStream(destination)?.use { it.write(file) } != null
	} catch (_: IOException) {
		false
	} catch (_: SecurityException) {
		false
	}
}

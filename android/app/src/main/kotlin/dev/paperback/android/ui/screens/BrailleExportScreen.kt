package dev.paperback.android.ui.screens

import android.widget.Toast
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.error
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.paperback.android.t
import dev.paperback.android.ui.components.pickerAnchorColors
import dev.paperback.android.ui.components.requestFocusIfPlaced
import dev.paperback.android.ui.components.requestFocusOnceSettled
import dev.paperback.android.ui.state.BrailleExporter
import dev.paperback.android.ui.state.BrailleField
import dev.paperback.android.ui.state.BrailleForm
import dev.paperback.android.ui.state.BrailleProgress
import dev.paperback.android.ui.state.CELLS_PER_LINE
import dev.paperback.android.ui.state.LINES_PER_PAGE
import kotlinx.coroutines.launch
import uniffi.paperback.BookDetails
import uniffi.paperback.BrailleFormat

/** A real destination rather than a dialog, so the fields get the whole window above the keyboard. */
@Composable
fun BrailleExportScreen(exporter: BrailleExporter, onOpenCodes: () -> Unit, onDismiss: () -> Unit) {
	val form by exporter.form.collectAsStateWithLifecycle()
	val progress by exporter.progress.collectAsStateWithLifecycle()
	val context = LocalContext.current
	val scope = rememberCoroutineScope()
	val launcher = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("*/*")) { uri ->
		if (uri == null) {
			exporter.cancelSaving()
		} else {
			scope.launch {
				val message = if (exporter.save(context, uri)) t("Document exported") else t("Failed to export document")
				Toast.makeText(context, message, Toast.LENGTH_SHORT).show()
			}
		}
	}
	LaunchedEffect(form == null) {
		if (form == null) onDismiss()
	}
	LaunchedEffect(progress) {
		if (progress is BrailleProgress.Translated) {
			exporter.choosingWhereToSave()
			launcher.launch(form?.fileName.orEmpty())
		}
	}
	form?.let {
		BrailleExportForm(
			form = it,
			isExporting = progress == BrailleProgress.Translating,
			onEdit = exporter::edit,
			onOpenCodes = onOpenCodes,
			onExport = exporter::export,
			onDismiss = onDismiss
		)
	}
	if (progress is BrailleProgress.WrongTable) {
		WrongTableDialog(onAnswer = exporter::acceptTable)
	}
}

@Composable
private fun WrongTableDialog(onAnswer: (Boolean) -> Unit) {
	AlertDialog(
		onDismissRequest = { onAnswer(false) },
		text = {
			Text(
				// TRANSLATORS: Question asked when the braille code chosen for exporting a document has no braille for many of its letters, as when an English code is chosen for a Russian book. Cancel goes back to choose another code.
				t(
					"This braille code has no braille for many of the letters in this document, so they would be exported as full cells. It may be for another language. Export anyway?"
				)
			)
		},
		confirmButton = { TextButton(onClick = { onAnswer(true) }) { Text(t("Export")) } },
		dismissButton = { TextButton(onClick = { onAnswer(false) }) { Text(t("Cancel")) } }
	)
}

private fun problemMessage(field: BrailleField): String = when (field) {
	BrailleField.CELLS -> sizeMessage(CELLS_PER_LINE)
	BrailleField.LINES -> sizeMessage(LINES_PER_PAGE)
	// TRANSLATORS: Error shown when exporting to eBraille without a title for the book
	BrailleField.TITLE -> t("Enter the book's title.")
	// TRANSLATORS: Error shown when exporting to eBraille without an author for the book
	BrailleField.AUTHOR -> t("Enter the book's author.")
	// TRANSLATORS: Error shown when exporting to eBraille without a copyright date, or with one that isn't a year or a full date
	BrailleField.COPYRIGHT_DATE ->
		t("Enter the book's copyright date as a year, like 2004, or a date, like 2004-10-31.")
	// TRANSLATORS: Error shown when exporting to eBraille without saying who is making the braille
	BrailleField.PRODUCER -> t("Enter who is making the braille, such as your name.")
}

private fun sizeMessage(range: IntRange): String =
	// TRANSLATORS: Error shown when a number typed for a page of braille is too small or too big. The first {} is the smallest it can be and the second the biggest
	t("Enter a number from {} to {}.", range.first.toString(), range.last.toString())

/** Apart from the exporter, so it can be tested without the core. [onExport] gives back the field that stops the export. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun BrailleExportForm(
	form: BrailleForm,
	isExporting: Boolean,
	onEdit: ((BrailleForm) -> BrailleForm) -> Unit,
	onOpenCodes: () -> Unit,
	onExport: () -> BrailleField?,
	onDismiss: () -> Unit
) {
	var problem by remember { mutableStateOf<BrailleField?>(null) }
	val focus = remember { BrailleField.entries.associateWith { FocusRequester() } }
	val title = when (form.format) {
		// TRANSLATORS: Title of the screen for exporting a document to braille
		BrailleFormat.BRF -> t("Export to Braille")
		// TRANSLATORS: Title of the screen for exporting a document to eBraille, the DAISY Consortium's format for braille books. "eBraille" is its name
		BrailleFormat.EBRAILLE -> t("Export to eBraille")
	}
	val editDetails: ((BookDetails) -> BookDetails) -> Unit = { change ->
		problem = null
		onEdit { it.copy(choices = it.choices.copy(details = change(it.choices.details))) }
	}
	Surface(
		modifier = Modifier.fillMaxSize().semantics { paneTitle = title },
		color = MaterialTheme.colorScheme.background
	) {
		Column(modifier = Modifier.fillMaxSize()) {
			TopAppBar(
				title = { Text(title) },
				navigationIcon = {
					IconButton(onClick = onDismiss) {
						Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = t("Back"))
					}
				}
			)
			Column(
				modifier = Modifier
					.fillMaxSize()
					.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom))
					.verticalScroll(rememberScrollState())
					.padding(16.dp),
				verticalArrangement = Arrangement.spacedBy(8.dp)
			) {
				form.tableLabel?.let { BrailleCodeButton(it, onOpenCodes) }

				@Composable
				fun Field(
					field: BrailleField,
					label: String,
					value: String,
					keyboard: KeyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Words),
					isLast: Boolean = false,
					onChange: (String) -> Unit
				) = FormField(
					label = label,
					value = value,
					problem = problem?.takeIf { it == field }?.let(::problemMessage),
					keyboard = keyboard.copy(imeAction = if (isLast) ImeAction.Done else ImeAction.Next),
					modifier = Modifier.focusRequester(focus.getValue(field)),
					onChange = onChange
				)
				when (form.format) {
					BrailleFormat.BRF -> {
						val number = KeyboardOptions(keyboardType = KeyboardType.Number)
						// TRANSLATORS: Label for how many braille cells fit on a line of the page or the braille display, when exporting a document to braille
						Field(BrailleField.CELLS, t("Cells per line"), form.cells, number) { typed ->
							problem = null
							onEdit { it.copy(cells = typed) }
						}
						// TRANSLATORS: Label for how many lines of braille fit on a page, when exporting a document to braille
						Field(BrailleField.LINES, t("Lines per page"), form.lines, number, isLast = true) { typed ->
							problem = null
							onEdit { it.copy(lines = typed) }
						}
					}
					BrailleFormat.EBRAILLE -> {
						val details = form.choices.details
						Field(BrailleField.TITLE, t("Title"), details.title) { typed ->
							editDetails { it.copy(title = typed) }
						}
						Field(BrailleField.AUTHOR, t("Author"), details.author) { typed ->
							editDetails { it.copy(author = typed) }
						}
						Field(
							BrailleField.COPYRIGHT_DATE,
							// TRANSLATORS: Label for the field with the copyright date of the book being exported to eBraille, which is a year or a full date
							t("Copyright year or date"),
							details.copyrightDate,
							// The number keyboards leave out the hyphen on some phones.
							KeyboardOptions(autoCorrectEnabled = false)
						) { typed -> editDetails { it.copy(copyrightDate = typed) } }
						// TRANSLATORS: Label for the field with the person or organization making the braille, when exporting a document to eBraille
						Field(BrailleField.PRODUCER, t("Braille made by"), details.producer, isLast = true) { typed ->
							editDetails { it.copy(producer = typed) }
						}
						WholeBookRow(details.isComplete) { whole -> editDetails { it.copy(isComplete = whole) } }
					}
				}
				Button(
					onClick = {
						problem = onExport()
						// The error is read as part of the field once focus lands there, which is also where it gets fixed.
						problem?.let { focus.getValue(it).requestFocusIfPlaced() }
					},
					modifier = Modifier.fillMaxWidth()
				) {
					// TRANSLATORS: Button that makes the braille file and goes on to choosing where to save it
					Text(t("Export"))
				}
				if (isExporting) {
					// The announcement says it, and a bar that only says it is moving would be one more thing to swipe past.
					LinearProgressIndicator(modifier = Modifier.fillMaxWidth().clearAndSetSemantics { })
				}
			}
		}
	}
}

@Composable
private fun BrailleCodeButton(label: String, onOpen: () -> Unit) {
	var isReturning by rememberSaveable { mutableStateOf(false) }
	val focus = remember { FocusRequester() }
	// So TalkBack goes on from here after the list of codes, rather than from the top of the screen.
	LaunchedEffect(Unit) {
		if (isReturning) focus.requestFocusOnceSettled()
		isReturning = false
	}
	// A button alone takes no focus on a touchscreen.
	val isTouch = LocalInputModeManager.current.inputMode == InputMode.Touch
	OutlinedButton(
		onClick = {
			isReturning = true
			onOpen()
		},
		colors = pickerAnchorColors(),
		modifier = Modifier
			.fillMaxWidth()
			.focusRequester(focus)
			.then(if (isTouch) Modifier.focusable() else Modifier)
	) {
		// TRANSLATORS: Label for the choice of the braille code, such as Unified English Braille, that a document is exported in
		Text("${t("Braille code")}: $label", modifier = Modifier.weight(1f))
	}
}

@Composable
private fun FormField(
	label: String,
	value: String,
	problem: String?,
	keyboard: KeyboardOptions,
	modifier: Modifier,
	onChange: (String) -> Unit
) {
	OutlinedTextField(
		value = value,
		onValueChange = onChange,
		label = { Text(label) },
		singleLine = true,
		isError = problem != null,
		// Spoken through the field's error instead, so it isn't read twice.
		supportingText = problem?.let { { Text(it, modifier = Modifier.clearAndSetSemantics { }) } },
		keyboardOptions = keyboard,
		modifier = modifier.fillMaxWidth().semantics { if (problem != null) error(problem) }
	)
}

@Composable
private fun WholeBookRow(isWhole: Boolean, onChange: (Boolean) -> Unit) {
	Row(
		modifier = Modifier
			.fillMaxWidth()
			.toggleable(value = isWhole, onValueChange = onChange, role = Role.Checkbox)
			.padding(vertical = 12.dp),
		verticalAlignment = Alignment.CenterVertically
	) {
		Checkbox(checked = isWhole, onCheckedChange = null)
		// TRANSLATORS: Checkbox on the screen for exporting to eBraille. Unchecked, the exported file says it holds only part of the book
		Text(t("This is the whole book"), modifier = Modifier.padding(start = 8.dp))
	}
}

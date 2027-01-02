package dev.paperback.android.ui.screens

import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.paperback.android.t
import dev.paperback.android.ui.components.requestFocusOnceSettled
import dev.paperback.android.ui.state.BrailleExporter
import dev.paperback.android.ui.state.matchingTables
import uniffi.paperback.BrailleTableFfi

@Composable
fun BrailleCodesScreen(exporter: BrailleExporter, onDismiss: () -> Unit) {
	val form by exporter.form.collectAsStateWithLifecycle()
	BrailleCodeList(
		tables = form?.tables.orEmpty(),
		current = form?.choices?.table,
		onChoose = { table ->
			exporter.edit { it.copy(choices = it.choices.copy(table = table.fileName)) }
			onDismiss()
		},
		onDismiss = onDismiss
	)
}

/** A screen with a search rather than a menu, since there are more than a hundred codes. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun BrailleCodeList(
	tables: List<BrailleTableFfi>,
	current: String?,
	onChoose: (BrailleTableFfi) -> Unit,
	onDismiss: () -> Unit
) {
	var query by rememberSaveable { mutableStateOf("") }
	val shown = remember(tables, query) { matchingTables(tables, query) }
	val start = remember { tables.indexOfFirst { it.fileName == current } }
	val listState = rememberLazyListState(initialFirstVisibleItemIndex = start.coerceAtLeast(0))
	var hasStarted by rememberSaveable { mutableStateOf(false) }
	val title = t("Braille code")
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
			OutlinedTextField(
				value = query,
				onValueChange = { query = it },
				// TRANSLATORS: Label of the field that narrows the list of braille codes to those with the typed words in their names
				label = { Text(t("Search")) },
				leadingIcon = { Icon(Icons.Filled.Search, contentDescription = null) },
				singleLine = true,
				keyboardOptions = KeyboardOptions(autoCorrectEnabled = false, imeAction = ImeAction.Search),
				modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp)
			)
			// Always here, as a live region that appears along with its text isn't read.
			Text(
				// TRANSLATORS: Shown and announced when no braille code has the typed words in its name
				if (shown.isEmpty()) t("No braille codes found.") else "",
				modifier = Modifier.padding(horizontal = 16.dp).semantics { liveRegion = LiveRegionMode.Polite }
			)
			LazyColumn(
				state = listState,
				modifier = Modifier.fillMaxSize().selectableGroup(),
				contentPadding = WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom).asPaddingValues()
			) {
				items(shown, key = { it.fileName }) { table ->
					val isCurrent = table.fileName == current
					val focus = remember { FocusRequester() }
					if (isCurrent) {
						// So TalkBack starts on the chosen code rather than the Back button.
						LaunchedEffect(Unit) {
							if (!hasStarted) focus.requestFocusOnceSettled()
							hasStarted = true
						}
					}
					// A selectable row alone takes no focus on a touchscreen.
					val isTouch = LocalInputModeManager.current.inputMode == InputMode.Touch
					ListItem(
						leadingContent = { RadioButton(selected = isCurrent, onClick = null) },
						modifier = Modifier
							.focusRequester(focus)
							.then(if (isCurrent && isTouch) Modifier.focusable() else Modifier)
							.selectable(selected = isCurrent, role = Role.RadioButton) { onChoose(table) }
					) { Text(table.label) }
				}
			}
		}
	}
}

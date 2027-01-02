package dev.paperback.android.ui.screens

import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.paperback.android.t
import dev.paperback.android.ui.components.requestFocusOnceSettled
import dev.paperback.android.ui.state.MainScreenViewModel
import dev.paperback.android.ui.state.activeTab
import dev.paperback.android.ui.state.isOnlyVersionOn
import uniffi.paperback.Rendition

@Composable
fun VersionsScreen(viewModel: MainScreenViewModel, onDismiss: () -> Unit) {
	val state by viewModel.uiState.collectAsStateWithLifecycle()
	val tab = state.activeTab
	var chosen by remember { mutableStateOf<String?>(null) }
	val isRead = chosen != null && tab?.version?.path == chosen
	// The screen stays until the version has been read, so TalkBack doesn't start on the old one.
	LaunchedEffect(isRead) {
		if (isRead) onDismiss()
	}
	VersionList(
		versions = tab?.versions.orEmpty(),
		current = tab?.currentVersion,
		isOn = { it.path !in tab?.passedOverVersions.orEmpty() },
		isOnlyOn = { tab?.isOnlyVersionOn(it) == true },
		onChoose = {
			viewModel.versions.read(it.path)
			chosen = it.path
		},
		onTurn = { version, on -> viewModel.versions.setOn(version.path, on) },
		onDismiss = onDismiss
	)
}

/** Apart from the view model, so it can be tested without the core. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun VersionList(
	versions: List<Rendition>,
	current: Rendition?,
	isOn: (Rendition) -> Boolean,
	isOnlyOn: (Rendition) -> Boolean,
	onChoose: (Rendition) -> Unit,
	onTurn: (Rendition, Boolean) -> Unit,
	onDismiss: () -> Unit
) {
	var isEditing by remember { mutableStateOf(false) }
	val start = remember { current?.path }
	var hasStarted by remember { mutableStateOf(false) }
	// TRANSLATORS: Title of the screen listing a book's versions, such as the translations in a Bible that holds several
	val title = t("Versions")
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
				},
				actions = {
					TextButton(onClick = { isEditing = !isEditing }) {
						// TRANSLATORS: Button on the Versions screen that turns its list into switches for which versions stepping passes over; Done turns it back
						Text(if (isEditing) t("Done") else t("Edit"))
					}
				}
			)
			LazyColumn(
				modifier = Modifier.fillMaxSize().then(if (isEditing) Modifier else Modifier.selectableGroup()),
				contentPadding = WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom).asPaddingValues()
			) {
				items(versions, key = { it.path }) { version ->
					if (isEditing) {
						VersionSwitch(version, isOn(version), enabled = !isOnlyOn(version)) { onTurn(version, it) }
					} else {
						val isCurrent = version.path == current?.path
						val modifier = if (version.path == start) {
							val focus = remember { FocusRequester() }
							// So TalkBack starts on the version being read rather than the Back button. From the row, since the list has none yet when the screen opens.
							LaunchedEffect(Unit) {
								if (!hasStarted) focus.requestFocusOnceSettled()
								hasStarted = true
							}
							// A selectable row alone takes no focus on a touchscreen.
							val isTouch = LocalInputModeManager.current.inputMode == InputMode.Touch
							Modifier.focusRequester(focus).then(if (isTouch) Modifier.focusable() else Modifier)
						} else {
							Modifier
						}
						VersionChoice(version, isCurrent, modifier) { onChoose(version) }
					}
				}
			}
		}
	}
}

@Composable
private fun VersionChoice(version: Rendition, isCurrent: Boolean, modifier: Modifier, onChoose: () -> Unit) {
	ListItem(
		leadingContent = { RadioButton(selected = isCurrent, onClick = null) },
		modifier = modifier.selectable(selected = isCurrent, role = Role.RadioButton, onClick = onChoose)
	) { Text(version.label) }
}

@Composable
private fun VersionSwitch(version: Rendition, isOn: Boolean, enabled: Boolean, onTurn: (Boolean) -> Unit) {
	ListItem(
		trailingContent = { Switch(checked = isOn, onCheckedChange = null, enabled = enabled) },
		modifier = Modifier.toggleable(value = isOn, enabled = enabled, role = Role.Switch, onValueChange = onTurn)
	) { Text(version.label) }
}

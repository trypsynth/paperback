package dev.paperback.android.ui.screens

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import dev.paperback.android.t
import dev.paperback.android.ui.components.requestFocusIfPlaced
import dev.paperback.android.ui.dialogs.TreeExpandChevron
import dev.paperback.android.ui.dialogs.TreeRowTitle
import dev.paperback.android.ui.dialogs.applyTreeExpandSemantics
import dev.paperback.android.ui.dialogs.flattenVisibleTreeIndices
import dev.paperback.android.ui.dialogs.hasTreeChildren
import dev.paperback.android.ui.state.MainScreenViewModel
import dev.paperback.android.ui.state.activeTab

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TocScreen(viewModel: MainScreenViewModel = viewModel(), onDismiss: () -> Unit) {
	val state by viewModel.uiState.collectAsStateWithLifecycle()
	val tocState by viewModel.toc.state.collectAsStateWithLifecycle()
	val expandedTocIndices = tocState.expandedIndices
	val activeTocIndex = tocState.activeIndex
	val toc = state.activeTab?.toc.orEmpty()
	val listState = rememberLazyListState()
	val focusRequester = remember { FocusRequester() }
	val levelAt = remember(toc) { { index: Int -> toc[index].level } }
	val visibleTocIndices = remember(toc, expandedTocIndices) {
		flattenVisibleTreeIndices(toc.size, levelAt, expandedTocIndices)
	}

	LaunchedEffect(Unit) { viewModel.prepareToc() }

	LaunchedEffect(activeTocIndex) {
		val active = activeTocIndex ?: return@LaunchedEffect
		val visibleIndex = visibleTocIndices.indexOf(active)
		if (visibleIndex != -1) {
			listState.scrollToItem(visibleIndex)
			focusRequester.requestFocusIfPlaced()
		}
	}

	Surface(
		modifier = Modifier.fillMaxSize().semantics { paneTitle = t("Table of Contents") },
		color = MaterialTheme.colorScheme.surface
	) {
		Column(modifier = Modifier.fillMaxSize()) {
			TopAppBar(
				title = {
					// TRANSLATORS: Title heading at the top of the Table of Contents screen
					Text(t("Table of Contents"))
				},
				navigationIcon = {
					IconButton(onClick = onDismiss) {
						// TRANSLATORS: Accessibility label for the back button that leaves the settings screen
						Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = t("Back"))
					}
				}
			)
			LazyColumn(
				state = listState,
				modifier = Modifier.fillMaxSize(),
				// Otherwise the navigation bar half covers the last row; the top bar pads itself.
				contentPadding = WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom).asPaddingValues()
			) {
				if (toc.isEmpty()) {
					item {
						// TRANSLATORS: Explanation on the contents screen when the document has no chapters
						Text(t("No table of contents."), modifier = Modifier.padding(16.dp))
					}
				}
				items(visibleTocIndices.size) { i ->
					val originalIndex = visibleTocIndices[i]
					val item = toc[originalIndex]
					val hasChildren = hasTreeChildren(toc.size, levelAt, originalIndex)
					val isExpanded = expandedTocIndices.contains(originalIndex)
					val isActive = originalIndex == activeTocIndex
					val paddingLeft = (16 + (item.level * 16)).dp
					Row(
						modifier = Modifier
							.fillMaxWidth()
							.then(if (isActive) Modifier.focusRequester(focusRequester) else Modifier)
							// TRANSLATORS: TalkBack action label for a table of contents entry, read as "double tap to go to chapter"
							.clickable(onClickLabel = t("go to chapter")) {
								viewModel.reading.updateTtsPosition(item.position)
								onDismiss()
							}.semantics(mergeDescendants = true) {
								// Indentation shows the level on screen, so the number is spoken rather than drawn.
								// TRANSLATORS: TalkBack description of a table of contents entry: its title, then how deep it sits
								contentDescription = t("{}, Level {}", item.title, (item.level + 1).toString())
								if (isActive) {
									selected = true
								}
								applyTreeExpandSemantics(hasChildren, isExpanded) {
									viewModel.toc.toggleExpanded(originalIndex)
								}
							}.padding(start = paddingLeft, end = 16.dp, top = 8.dp, bottom = 8.dp),
						verticalAlignment = Alignment.CenterVertically
					) {
						TreeExpandChevron(hasChildren, isExpanded) { viewModel.toc.toggleExpanded(originalIndex) }
						TreeRowTitle(
							text = item.title,
							style = if (isActive) {
								MaterialTheme.typography.titleMedium
							} else {
								MaterialTheme.typography.bodyLarge
							},
							color = if (isActive) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface,
							modifier = Modifier.weight(1f).padding(start = 8.dp)
						)
					}
				}
			}
		}
	}
}

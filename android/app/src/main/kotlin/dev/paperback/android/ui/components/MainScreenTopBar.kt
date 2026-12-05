package dev.paperback.android.ui.components

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.*
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Bookmark
import androidx.compose.material.icons.filled.BookmarkBorder
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.paperback.android.t
import dev.paperback.android.ui.screens.noteActionLabel
import dev.paperback.android.ui.state.MainScreenUiState
import uniffi.paperback.BookmarkFfi
import uniffi.paperback.PageLayout

private const val TITLE_TRAVERSAL_INDEX = 0f
private const val OPEN_BOOK_TRAVERSAL_INDEX = 1f
private const val BOOKMARK_TRAVERSAL_INDEX = 1.5f
private const val MORE_OPTIONS_TRAVERSAL_INDEX = 2f
private const val TABS_TRAVERSAL_INDEX = 3f

/** One definition for both the visible menu item and the TalkBack custom action, so the two can't drift out of sync. */
private data class MenuAction(val label: String, val onClick: () -> Unit)

private fun List<MenuAction>.toCustomActions(): List<CustomAccessibilityAction> = map { action ->
	CustomAccessibilityAction(action.label) {
		action.onClick()
		true
	}
}

@Composable
private fun MenuActionItems(actions: List<MenuAction>, onItemClick: () -> Unit) {
	actions.forEach { action ->
		DropdownMenuItem(
			text = { Text(action.label) },
			onClick = {
				onItemClick()
				action.onClick()
			}
		)
	}
}

/** Null hands the document back to the page layout chosen in Settings. */
@Composable
private fun pageLayoutChoices(): List<Pair<PageLayout?, String>> = listOf(
	// TRANSLATORS: Choice in the Page Layout menu: the open PDF or XPS document follows the page layout chosen for all documents in Settings
	null to t("Same as Other Documents"),
	// TRANSLATORS: Choice in the Page Layout menu: the open document's pages are read in the order the document gives, from its tags where it has them, with wrapped lines joined into paragraphs
	PageLayout.AUTOMATIC to t("Automatic"),
	// TRANSLATORS: Choice in the Page Layout menu: the open document's own reading order is ignored and the columns of each page are found from where the text sits, for documents read out of order
	PageLayout.COLUMNS to t("By Columns"),
	// TRANSLATORS: Choice in the Page Layout menu: like By Columns, but every line is kept apart instead of joined into paragraphs, for code, poetry and lists of clauses
	PageLayout.LINES to t("By Columns, Every Line Apart")
)

@OptIn(ExperimentalFoundationApi::class, ExperimentalMaterial3Api::class)
@Composable
fun MainScreenTopBar(
	state: MainScreenUiState,
	isTextMode: Boolean,
	isSpeaking: Boolean,
	onOpenBook: () -> Unit,
	onTocOpen: () -> Unit,
	onTabSelect: (Int) -> Unit,
	onTabClose: (Int) -> Unit,
	onCloseAll: () -> Unit,
	onToggleTextMode: () -> Unit,
	onTogglePlayPause: () -> Unit,
	onRecentsOpen: () -> Unit,
	onGoToOpen: () -> Unit,
	onFindOpen: () -> Unit,
	onWordCountOpen: () -> Unit,
	onDocumentInfoOpen: () -> Unit,
	onSettingsOpen: () -> Unit,
	onSleepTimerOpen: () -> Unit,
	onElementsOpen: () -> Unit,
	onExportDocumentOpen: () -> Unit,
	onExportSettings: () -> Unit,
	onImportSettings: () -> Unit,
	onOpenFromUrl: () -> Unit,
	onHelpOpen: () -> Unit,
	onPageLayoutChange: (PageLayout?) -> Unit = {},
	bookmarkHere: BookmarkFfi? = null,
	onToggleBookmark: () -> Unit = {},
	onBookmarkNote: () -> Unit = {},
	onBookmarksOpen: () -> Unit = {}
) {
	var moreOptionsExpanded by remember { mutableStateOf(false) }
	var pageLayoutExpanded by remember { mutableStateOf(false) }
	val bookMenuActions = listOf(
		// TRANSLATORS: Menu item / accessibility action that downloads a document from a web link and opens it
		MenuAction(t("Open from URL..."), onOpenFromUrl),
		MenuAction(
			// TRANSLATORS: Menu item / accessibility action to import a document's saved settings and bookmarks from a .paperback file
			t("Import Document Data"),
			onImportSettings
		),
		MenuAction(
			// TRANSLATORS: Menu item / accessibility action to export a document's saved settings and bookmarks to a .paperback file
			t("Export Document Data"),
			onExportSettings
		)
	)
	// TRANSLATORS: Accessibility label for the overflow icon button that opens the options menu
	val moreOptionsLabel = t("More Options")

	Column(
		modifier = Modifier
			.fillMaxWidth()
			.windowInsetsPadding(WindowInsets.statusBars)
			.padding(horizontal = 16.dp, vertical = 8.dp)
			.semantics { isTraversalGroup = true }
	) {
		val titleText = if (state is MainScreenUiState.Success) {
			state.activeTab?.title ?: "Paperback"
		} else {
			"Paperback"
		}
		Text(
			text = titleText,
			style = MaterialTheme.typography.headlineSmall,
			fontWeight = FontWeight.Bold,
			modifier = Modifier.padding(bottom = 16.dp).semantics {
				heading()
				traversalIndex = TITLE_TRAVERSAL_INDEX
			}
		)
		Row(
			modifier = Modifier.fillMaxWidth().padding(bottom = 16.dp),
			horizontalArrangement = Arrangement.SpaceBetween,
			verticalAlignment = Alignment.Top
		) {
			Column(horizontalAlignment = Alignment.Start) {
				var openBookMenuExpanded by remember { mutableStateOf(false) }
				Box {
					Surface(
						shape = ButtonDefaults.shape,
						color = MaterialTheme.colorScheme.primary,
						contentColor = MaterialTheme.colorScheme.onPrimary,
						modifier = Modifier
							.combinedClickable(
								role = Role.Button,
								onClick = onOpenBook,
								onLongClick = { openBookMenuExpanded = true },
								// TRANSLATORS: TalkBack action label for a long press that opens the import and export menu
								onLongClickLabel = t("show import and export options")
							).semantics {
								traversalIndex = OPEN_BOOK_TRAVERSAL_INDEX
								customActions = bookMenuActions.toCustomActions()
							}
					) {
						Row(
							modifier = Modifier.padding(horizontal = 24.dp, vertical = 10.dp),
							horizontalArrangement = Arrangement.Center,
							verticalAlignment = Alignment.CenterVertically
						) {
							// TRANSLATORS: Button label to open a document; long-pressing the button reveals import/export options
							Text(t("Open Book"), fontWeight = FontWeight.Medium)
						}
					}
					DropdownMenu(
						expanded = openBookMenuExpanded,
						onDismissRequest = { openBookMenuExpanded = false }
					) {
						MenuActionItems(bookMenuActions) { openBookMenuExpanded = false }
					}
				}
			}
			if (state is MainScreenUiState.Success && state.tabs.isNotEmpty()) {
				// An audio-only book's text is one blank line per file, so Text Mode, elements, word count and export have nothing to work with.
				val isAudioOnly = state.activeTab?.isAudioOnly == true
				val menuActions = buildList {
					if (!isAudioOnly) {
						add(
							MenuAction(
								// TRANSLATORS: Menu item / accessibility action toggling between the read-aloud view and the plain text view; label names the mode that tapping it switches TO
								if (isTextMode) t("Switch to TTS Mode") else t("Switch to Text Mode"),
								onToggleTextMode
							)
						)
					}
					if (isTextMode && !isAudioOnly) {
						add(
							MenuAction(
								// TRANSLATORS: Menu item / accessibility action toggling text-to-speech playback; label names the action that tapping it performs
								if (isSpeaking) t("Pause Read Aloud") else t("Read Aloud"),
								onTogglePlayPause
							)
						)
					}
					if (state.activeTab != null) {
						add(
							MenuAction(
								// TRANSLATORS: Menu item / accessibility action to open the table of contents for the current document
								t("Table of Contents"),
								onTocOpen
							)
						)
						// TRANSLATORS: Menu item / accessibility action opening the list of the document's bookmarks and notes
						add(MenuAction(t("Bookmarks"), onBookmarksOpen))
						if (!isAudioOnly) {
							// TRANSLATORS: Menu item / accessibility action to open the export document dialog
							add(MenuAction(t("Export As"), onExportDocumentOpen))
						}
						if (state.activeTab?.hasPageLayout == true) {
							// TRANSLATORS: Menu item / accessibility action opening the choices of how the open PDF or XPS document's pages are put in reading order and paragraphs
							add(MenuAction(t("Page Layout")) { pageLayoutExpanded = true })
						}
					}
					if (!isAudioOnly) {
						add(
							MenuAction(
								// TRANSLATORS: Menu item / accessibility action to open the list of headings and links in the current document
								t("Elements List"),
								onElementsOpen
							)
						)
					}
					if (!isAudioOnly) {
						add(
							MenuAction(
								// TRANSLATORS: Menu item / accessibility action to open the find/search bar
								t("Find"),
								onFindOpen
							)
						)
					}
					add(
						MenuAction(
							// TRANSLATORS: Menu item / accessibility action to open the go-to dialog, for jumping to a page, line, or percentage
							t("Go To"),
							onGoToOpen
						)
					)
					add(
						MenuAction(
							// TRANSLATORS: Menu item / accessibility action to open the list of recently opened documents
							t("Recent Documents"),
							onRecentsOpen
						)
					)
					add(
						MenuAction(
							// TRANSLATORS: Menu item / accessibility action closing every open document
							t("Close All"),
							onCloseAll
						)
					)
					if (!isAudioOnly) {
						add(
							MenuAction(
								// TRANSLATORS: Menu item / accessibility action to show word/character/line count statistics for the current document
								t("Word Count"),
								onWordCountOpen
							)
						)
					}
					add(
						MenuAction(
							// TRANSLATORS: Menu item / accessibility action to show metadata (title, author, etc.) about the current document
							t("Document Info"),
							onDocumentInfoOpen
						)
					)
					add(
						MenuAction(
							// TRANSLATORS: Menu item / accessibility action to open the sleep timer dialog
							t("Sleep Timer"),
							onSleepTimerOpen
						)
					)
					add(
						MenuAction(
							// TRANSLATORS: Menu item / accessibility action to open the in-app help document
							t("Help"),
							onHelpOpen
						)
					)
					add(
						MenuAction(
							// TRANSLATORS: Menu item / accessibility action to open the app's settings
							t("Settings"),
							onSettingsOpen
						)
					)
				}
				Row(verticalAlignment = Alignment.CenterVertically) {
					if (state.activeTab != null) {
						BookmarkTopBarButton(bookmarkHere, onToggleBookmark, onBookmarkNote, onBookmarksOpen)
					}
					Box {
						IconButton(
							onClick = { moreOptionsExpanded = true },
							modifier = Modifier.semantics {
								traversalIndex = MORE_OPTIONS_TRAVERSAL_INDEX
								// TRANSLATORS: TalkBack action on the top bar's overflow button, which opens its menu
								this.onClick(label = t("Show all options in a menu")) {
									moreOptionsExpanded = true
									true
								}
								customActions = menuActions.toCustomActions()
							}
						) {
							Icon(Icons.Filled.MoreVert, contentDescription = moreOptionsLabel)
						}
						DropdownMenu(
							expanded = moreOptionsExpanded,
							onDismissRequest = { moreOptionsExpanded = false }
						) {
							MenuActionItems(menuActions) { moreOptionsExpanded = false }
						}
						val ownPageLayout = state.activeTab?.ownPageLayout
						DropdownMenu(expanded = pageLayoutExpanded, onDismissRequest = { pageLayoutExpanded = false }) {
							pageLayoutChoices().forEach { (layout, label) ->
								PickerMenuItem(label = label, selected = layout == ownPageLayout) {
									pageLayoutExpanded = false
									onPageLayoutChange(layout)
								}
							}
						}
					}
				}
			} else {
				var emptyMenuExpanded by remember { mutableStateOf(false) }
				val emptyMenuActions = listOf(
					// TRANSLATORS: Menu item / accessibility action to open the in-app help document, shown in the top bar menu when no document is open
					MenuAction(t("Help"), onHelpOpen),
					// TRANSLATORS: Menu item / accessibility action to open the app's settings, shown in the top bar menu when no document is open
					MenuAction(t("Settings"), onSettingsOpen)
				)
				Box {
					IconButton(
						onClick = { emptyMenuExpanded = true },
						modifier = Modifier.semantics {
							traversalIndex = MORE_OPTIONS_TRAVERSAL_INDEX
							// TRANSLATORS: TalkBack action on the top bar's overflow button, which opens its menu
							this.onClick(label = t("Show all options in a menu")) {
								emptyMenuExpanded = true
								true
							}
							customActions = emptyMenuActions.toCustomActions()
						}
					) {
						Icon(Icons.Filled.MoreVert, contentDescription = moreOptionsLabel)
					}
					DropdownMenu(
						expanded = emptyMenuExpanded,
						onDismissRequest = { emptyMenuExpanded = false }
					) {
						MenuActionItems(emptyMenuActions) { emptyMenuExpanded = false }
					}
				}
			}
		}
		if (state is MainScreenUiState.Success && state.tabs.isNotEmpty()) {
			PrimaryScrollableTabRow(
				selectedTabIndex = state.activeTabIndex,
				edgePadding = 8.dp,
				modifier = Modifier.fillMaxWidth().semantics {
					isTraversalGroup = true
					traversalIndex = TABS_TRAVERSAL_INDEX
				}
			) {
				state.tabs.forEachIndexed { index, tab ->
					Tab(
						selected = state.activeTabIndex == index,
						onClick = { onTabSelect(index) },
						modifier = Modifier.semantics {
							customActions = listOf(
								CustomAccessibilityAction(
									// TRANSLATORS: TalkBack action on a document tab that closes it; {} is the document's title
									label = t("Close {}", tab.title),
									action = {
										onTabClose(index)
										true
									}
								)
							)
						},
						text = {
							Row(verticalAlignment = Alignment.CenterVertically) {
								Text(
									tab.title,
									maxLines = 1,
									overflow = TextOverflow.Ellipsis,
									modifier = Modifier.widthIn(max = 150.dp)
								)
								Spacer(modifier = Modifier.width(4.dp))
								IconButton(
									onClick = { onTabClose(index) },
									modifier = Modifier.size(24.dp).clearAndSetSemantics { }
								) {
									Icon(
										Icons.Filled.Close,
										contentDescription = null,
										modifier = Modifier.size(16.dp)
									)
								}
							}
						}
					)
				}
			}
		}
	}
}

/** Tap marks or unmarks the paragraph being read; a long press, or TalkBack's actions, reach the note and the list. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun BookmarkTopBarButton(here: BookmarkFfi?, onToggle: () -> Unit, onNote: () -> Unit, onList: () -> Unit) {
	var menuExpanded by remember { mutableStateOf(false) }
	val hasNote = !here?.note.isNullOrEmpty()
	val actions = listOf(
		MenuAction(noteActionLabel(hasNote), onNote),
		MenuAction(t("Bookmarks"), onList)
	)
	// TRANSLATORS: Accessibility label of the reading screen's button that marks or unmarks the current paragraph with a bookmark
	val label = t("Bookmark")
	Box {
		Box(
			modifier = Modifier
				.size(48.dp)
				.combinedClickable(
					role = Role.Button,
					onClick = onToggle,
					onLongClick = { menuExpanded = true },
					// TRANSLATORS: TalkBack action label for a long press on the bookmark button, which opens its note and list options
					onLongClickLabel = t("show note and bookmark options")
				).semantics {
					traversalIndex = BOOKMARK_TRAVERSAL_INDEX
					selected = here != null
					// TRANSLATORS: TalkBack state of the bookmark button when the bookmark at the current paragraph has a note
					if (hasNote) stateDescription = t("Has note")
					customActions = actions.toCustomActions()
				},
			contentAlignment = Alignment.Center
		) {
			Icon(if (here == null) Icons.Filled.BookmarkBorder else Icons.Filled.Bookmark, contentDescription = label)
		}
		DropdownMenu(expanded = menuExpanded, onDismissRequest = { menuExpanded = false }) {
			MenuActionItems(actions) { menuExpanded = false }
		}
	}
}

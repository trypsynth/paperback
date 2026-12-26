package dev.paperback.android.ui.components

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.HelpOutline
import androidx.compose.material.icons.automirrored.filled.List
import androidx.compose.material.icons.automirrored.filled.MenuBook
import androidx.compose.material.icons.filled.AccountTree
import androidx.compose.material.icons.filled.Bookmark
import androidx.compose.material.icons.filled.BookmarkBorder
import androidx.compose.material.icons.filled.Bookmarks
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.FileDownload
import androidx.compose.material.icons.filled.FileUpload
import androidx.compose.material.icons.filled.FolderOpen
import androidx.compose.material.icons.filled.Headphones
import androidx.compose.material.icons.filled.History
import androidx.compose.material.icons.filled.Info
import androidx.compose.material.icons.filled.IosShare
import androidx.compose.material.icons.filled.Link
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.filled.MyLocation
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.Timer
import androidx.compose.material.icons.filled.Translate
import androidx.compose.material.icons.filled.ViewColumn
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.paperback.android.t
import dev.paperback.android.ui.screens.noteActionLabel
import dev.paperback.android.ui.state.MainScreenUiState
import uniffi.paperback.BookmarkFfi
import uniffi.paperback.PageLayout
import uniffi.paperback.TextEncodingFfi

/** One definition for both the visible menu item and the TalkBack custom action, so the two can't drift out of sync. */
private data class MenuAction(val label: String, val icon: ImageVector? = null, val onClick: () -> Unit)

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
			leadingIcon = action.icon?.let { icon -> { Icon(icon, contentDescription = null) } },
			onClick = {
				onItemClick()
				action.onClick()
			}
		)
	}
}

/** A titled group of the overflow menu, as Material's menus group items; the title is a heading so TalkBack can jump between groups. */
private data class MenuGroup(val title: String?, val actions: List<MenuAction>)

@Composable
private fun MenuGroups(groups: List<MenuGroup>, onItemClick: () -> Unit) {
	groups.filter { it.actions.isNotEmpty() }.forEachIndexed { index, group ->
		if (index > 0) HorizontalDivider(modifier = Modifier.padding(vertical = 4.dp))
		group.title?.let { title ->
			Text(
				title,
				style = MaterialTheme.typography.labelMedium,
				color = MaterialTheme.colorScheme.primary,
				modifier = Modifier.padding(horizontal = 12.dp, vertical = 8.dp).semantics { heading() }
			)
		}
		MenuActionItems(group.actions, onItemClick)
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
	PageLayout.LINES to t("By Columns, Every Line Apart"),
	// TRANSLATORS: Choice in the Page Layout menu: like Automatic, the open document's pages are read in the order the document gives, but every line is kept apart instead of joined into paragraphs. No columns are looked for, so a table's wrapped cells stay together
	PageLayout.DRAWN_LINES to t("Every Line Apart, in the Document's Order")
)

@OptIn(ExperimentalMaterial3Api::class)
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
	onTextModeChange: (Boolean) -> Unit,
	onTogglePlayPause: () -> Unit,
	onRecentsOpen: () -> Unit,
	onGoToOpen: () -> Unit,
	onFindOpen: () -> Unit,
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
	encodings: List<TextEncodingFfi> = emptyList(),
	onEncodingChange: (String?) -> Unit = {},
	bookmarkHere: BookmarkFfi? = null,
	onToggleBookmark: () -> Unit = {},
	onBookmarkNote: () -> Unit = {},
	onBookmarksOpen: () -> Unit = {}
) {
	val success = state as? MainScreenUiState.Success
	val activeTab = success?.activeTab
	// An audio-only book's text is one blank line per file, so reading its text, elements, find and export have nothing to work with.
	val isAudioOnly = activeTab?.isAudioOnly == true
	Column(modifier = Modifier.fillMaxWidth()) {
		TopAppBar(
			title = {
				Text(
					activeTab?.title ?: "Paperback",
					maxLines = 1,
					overflow = TextOverflow.Ellipsis,
					modifier = Modifier.semantics { heading() }
				)
			},
			actions = {
				OpenBookButton(onOpenBook, onOpenFromUrl, onImportSettings, onExportSettings, hasDocument = activeTab != null)
				if (activeTab != null) {
					BookmarkTopBarButton(bookmarkHere, onToggleBookmark, onBookmarkNote, onBookmarksOpen)
				}
				var pageLayoutExpanded by remember { mutableStateOf(false) }
				var encodingExpanded by remember { mutableStateOf(false) }
				val groups = if (activeTab == null) {
					listOf(MenuGroup(null, helpAndSettings(onHelpOpen, onSettingsOpen)))
				} else {
					listOf(
						MenuGroup(
							// TRANSLATORS: Heading over the document actions menu's group of ways to move around the book: contents, elements, bookmarks, find and go to
							t("Navigate"),
							buildList {
								// TRANSLATORS: Menu item / accessibility action to open the table of contents for the current document
								add(MenuAction(t("Table of Contents"), Icons.AutoMirrored.Filled.List, onTocOpen))
								if (!isAudioOnly) {
									// TRANSLATORS: Menu item / accessibility action to open the list of headings and links in the current document
									add(MenuAction(t("Elements List"), Icons.Filled.AccountTree, onElementsOpen))
								}
								// TRANSLATORS: Menu item / accessibility action opening the list of the document's bookmarks and notes
								add(MenuAction(t("Bookmarks"), Icons.Filled.Bookmarks, onBookmarksOpen))
								if (!isAudioOnly) {
									// TRANSLATORS: Menu item / accessibility action to open the find/search bar
									add(MenuAction(t("Find"), Icons.Filled.Search, onFindOpen))
								}
								// TRANSLATORS: Menu item / accessibility action to open the go-to dialog, for jumping to a page, line, or percentage
								add(MenuAction(t("Go To"), Icons.Filled.MyLocation, onGoToOpen))
							}
						),
						MenuGroup(
							// TRANSLATORS: Heading over the document actions menu's group of things about the open book: its speech, the sleep timer, page layout, info and export
							t("This Book"),
							buildList {
								// Listen has its own play button; Read has none, so reading aloud from the page you're on lives here.
								if (isTextMode && !isAudioOnly) {
									// TRANSLATORS: Menu item / accessibility action toggling text-to-speech playback; label names the action that tapping it performs
									val label = if (isSpeaking) t("Pause Read Aloud") else t("Read Aloud")
									add(MenuAction(label, if (isSpeaking) Icons.Filled.Pause else Icons.Filled.PlayArrow, onTogglePlayPause))
								}
								// TRANSLATORS: Menu item / accessibility action to open the sleep timer dialog
								add(MenuAction(t("Sleep Timer"), Icons.Filled.Timer, onSleepTimerOpen))
								if (activeTab.hasPageLayout) {
									// TRANSLATORS: Menu item / accessibility action opening the choices of how the open PDF or XPS document's pages are put in reading order and paragraphs
									add(MenuAction(t("Page Layout"), Icons.Filled.ViewColumn) { pageLayoutExpanded = true })
								}
								if (activeTab.takesTextEncoding) {
									// TRANSLATORS: Menu item / accessibility action opening a list of character encodings, for a text document whose letters come out wrong. Choosing one reads the document again in it
									add(MenuAction(t("Reopen with Encoding"), Icons.Filled.Translate) { encodingExpanded = true })
								}
								// TRANSLATORS: Menu item / accessibility action to show metadata (title, author, etc.) about the current document
								add(MenuAction(t("Document Info"), Icons.Filled.Info, onDocumentInfoOpen))
								if (!isAudioOnly) {
									// TRANSLATORS: Menu item / accessibility action to open the export document dialog
									add(MenuAction(t("Export As"), Icons.Filled.IosShare, onExportDocumentOpen))
								}
							}
						),
						MenuGroup(
							null,
							listOf(
								// TRANSLATORS: Menu item / accessibility action to open the list of recently opened documents
								MenuAction(t("Recent Documents"), Icons.Filled.History, onRecentsOpen),
								// TRANSLATORS: Menu item / accessibility action closing every open document
								MenuAction(t("Close All"), Icons.Filled.Close, onCloseAll)
							) + helpAndSettings(onHelpOpen, onSettingsOpen)
						)
					)
				}
				OverflowMenu(groups)
				val ownPageLayout = activeTab?.ownPageLayout
				DropdownMenu(expanded = pageLayoutExpanded, onDismissRequest = { pageLayoutExpanded = false }) {
					pageLayoutChoices().forEach { (layout, label) ->
						PickerMenuItem(label = label, selected = layout == ownPageLayout) {
							pageLayoutExpanded = false
							onPageLayoutChange(layout)
						}
					}
				}
				val ownEncoding = activeTab?.ownEncoding
				DropdownMenu(expanded = encodingExpanded, onDismissRequest = { encodingExpanded = false }) {
					// TRANSLATORS: First choice in the Reopen with Encoding menu: Paperback works out the open text document's character encoding itself
					val detected = null to t("Detect Automatically")
					(listOf(detected) + encodings.map { it.name to it.label }).forEach { (encoding, label) ->
						PickerMenuItem(label = label, selected = encoding == ownEncoding) {
							encodingExpanded = false
							onEncodingChange(encoding)
						}
					}
				}
			}
		)
		if (success != null && success.tabs.isNotEmpty()) {
			DocumentTabs(success, onTabSelect, onTabClose)
		}
		if (activeTab != null && !isAudioOnly) {
			ReadingModeSwitch(isTextMode, onTextModeChange)
		}
		if (activeTab != null) {
			TextButton(
				onClick = onTocOpen,
				modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp)
			) {
				Icon(Icons.AutoMirrored.Filled.List, contentDescription = null)
				Spacer(modifier = Modifier.width(8.dp))
				// TRANSLATORS: Button on the main reading screen that opens the current book's chapters
				Text(t("Table of Contents"))
			}
		}
	}
}

@Composable
private fun helpAndSettings(onHelpOpen: () -> Unit, onSettingsOpen: () -> Unit): List<MenuAction> = listOf(
	// TRANSLATORS: Menu item / accessibility action to open the in-app help document
	MenuAction(t("Help"), Icons.AutoMirrored.Filled.HelpOutline, onHelpOpen),
	// TRANSLATORS: Menu item / accessibility action to open the app's settings
	MenuAction(t("Settings"), Icons.Filled.Settings, onSettingsOpen)
)

@Composable
private fun OverflowMenu(groups: List<MenuGroup>) {
	var expanded by remember { mutableStateOf(false) }
	Box {
		IconButton(
			onClick = { expanded = true },
			modifier = Modifier.semantics {
				// TRANSLATORS: TalkBack action on the top bar's overflow button, which opens its menu
				this.onClick(label = t("Show all options in a menu")) {
					expanded = true
					true
				}
				customActions = groups.flatMap { it.actions }.toCustomActions()
			}
		) {
			// TRANSLATORS: Accessibility label for the overflow icon button that opens the options menu
			Icon(Icons.Filled.MoreVert, contentDescription = t("More Options"))
		}
		DropdownMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
			MenuGroups(groups) { expanded = false }
		}
	}
}

/** Tap picks a book; a long press, or TalkBack's actions, reach the other ways in and the document's data. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun OpenBookButton(
	onOpenBook: () -> Unit,
	onOpenFromUrl: () -> Unit,
	onImport: () -> Unit,
	onExport: () -> Unit,
	hasDocument: Boolean
) {
	var menuExpanded by remember { mutableStateOf(false) }
	val actions = buildList {
		// TRANSLATORS: Menu item / accessibility action that downloads a document from a web link and opens it
		add(MenuAction(t("Open from URL..."), Icons.Filled.Link, onOpenFromUrl))
		if (hasDocument) {
			// TRANSLATORS: Menu item / accessibility action to import a document's saved settings and bookmarks from a .paperback file
			add(MenuAction(t("Import Document Data"), Icons.Filled.FileDownload, onImport))
			// TRANSLATORS: Menu item / accessibility action to export a document's saved settings and bookmarks to a .paperback file
			add(MenuAction(t("Export Document Data"), Icons.Filled.FileUpload, onExport))
		}
	}
	Box {
		Box(
			modifier = Modifier
				.minimumInteractiveComponentSize()
				.size(40.dp)
				.clip(CircleShape)
				.combinedClickable(
					role = Role.Button,
					onClick = onOpenBook,
					onLongClick = { menuExpanded = true },
					// TRANSLATORS: TalkBack action label for a long press that opens the import and export menu
					onLongClickLabel = t("show import and export options")
				).semantics { customActions = actions.toCustomActions() },
			contentAlignment = Alignment.Center
		) {
			// TRANSLATORS: Button label to open a document; long-pressing the button reveals import/export options
			Icon(Icons.Filled.FolderOpen, contentDescription = t("Open Book"))
		}
		DropdownMenu(expanded = menuExpanded, onDismissRequest = { menuExpanded = false }) {
			MenuActionItems(actions) { menuExpanded = false }
		}
	}
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun DocumentTabs(state: MainScreenUiState.Success, onTabSelect: (Int) -> Unit, onTabClose: (Int) -> Unit) {
	PrimaryScrollableTabRow(
		selectedTabIndex = state.activeTabIndex,
		edgePadding = 8.dp,
		modifier = Modifier.fillMaxWidth()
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
						// Hidden: the tab's Close action does this for TalkBack, and a second stop would only repeat it.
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

/** Material's segmented buttons, which TalkBack reads as a pair of radio buttons, each saying whether it's chosen. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun ReadingModeSwitch(isTextMode: Boolean, onTextModeChange: (Boolean) -> Unit) {
	val modes = listOf(
		// TRANSLATORS: One side of the switch at the top of the reading screen: hear the book read aloud a passage at a time, with playback controls
		Triple(false, t("Listen"), Icons.Filled.Headphones),
		// TRANSLATORS: One side of the switch at the top of the reading screen: see the book's whole text and scroll through it
		Triple(true, t("Read"), Icons.AutoMirrored.Filled.MenuBook)
	)
	SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp)) {
		modes.forEachIndexed { index, (textMode, label, icon) ->
			SegmentedButton(
				selected = isTextMode == textMode,
				onClick = { if (isTextMode != textMode) onTextModeChange(textMode) },
				shape = SegmentedButtonDefaults.itemShape(index = index, count = modes.size),
				icon = {
					SegmentedButtonDefaults.Icon(active = isTextMode == textMode) {
						Icon(icon, contentDescription = null, modifier = Modifier.size(SegmentedButtonDefaults.IconSize))
					}
				}
			) {
				Text(label)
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
		MenuAction(noteActionLabel(hasNote), onClick = onNote),
		MenuAction(t("Bookmarks"), onClick = onList)
	)
	// TRANSLATORS: Accessibility label of the reading screen's button that marks or unmarks the current paragraph with a bookmark
	val label = t("Bookmark")
	Box {
		Box(
			modifier = Modifier
				.minimumInteractiveComponentSize()
				.size(40.dp)
				.clip(CircleShape)
				.combinedClickable(
					role = Role.Button,
					onClick = onToggle,
					onLongClick = { menuExpanded = true },
					// TRANSLATORS: TalkBack action label for a long press on the bookmark button, which opens its note and list options
					onLongClickLabel = t("show note and bookmark options")
				).semantics {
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

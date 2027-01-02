package dev.paperback.android

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.platform.LocalView
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.navigation3.runtime.entryProvider
import androidx.navigation3.runtime.rememberNavBackStack
import androidx.navigation3.ui.NavDisplay
import dev.paperback.android.ui.dialogs.BookmarkNoteDialog
import dev.paperback.android.ui.screens.AllDocumentsScreen
import dev.paperback.android.ui.screens.BookmarksScreen
import dev.paperback.android.ui.screens.BrailleCodesScreen
import dev.paperback.android.ui.screens.BrailleExportScreen
import dev.paperback.android.ui.screens.ElementsScreen
import dev.paperback.android.ui.screens.MainScreen
import dev.paperback.android.ui.screens.SettingsScreen
import dev.paperback.android.ui.screens.SpeechDictionaryScreen
import dev.paperback.android.ui.screens.TocScreen
import dev.paperback.android.ui.screens.VersionsScreen
import dev.paperback.android.ui.state.MainScreenViewModel
import dev.paperback.android.ui.state.OnScreenRequest

@Composable
fun MainNavigation() {
	val backStack = rememberNavBackStack(Main)
	val viewModel: MainScreenViewModel = viewModel()
	val view = LocalView.current
	// Here rather than in a screen, so what is said while another screen covers the reader is heard too.
	LaunchedEffect(view) {
		viewModel.accessibilityAnnouncement.collect { message ->
			@Suppress("DEPRECATION")
			view.announceForAccessibility(message)
		}
	}
	// Pushing a route that is already on top would stack a second copy of the same screen.
	OnScreenRequest(viewModel.navigation.settingsRequest) {
		if (backStack.lastOrNull() != SettingsRoute) backStack.add(SettingsRoute)
	}
	OnScreenRequest(viewModel.navigation.tocRequest) {
		if (backStack.lastOrNull() != TocRoute) backStack.add(TocRoute)
	}
	OnScreenRequest(viewModel.navigation.allDocumentsRequest) {
		if (backStack.lastOrNull() != AllDocumentsRoute) backStack.add(AllDocumentsRoute)
	}
	OnScreenRequest(viewModel.navigation.elementsRequest) {
		if (backStack.lastOrNull() != ElementsRoute) backStack.add(ElementsRoute)
	}
	OnScreenRequest(viewModel.navigation.bookmarksRequest) {
		if (backStack.lastOrNull() != BookmarksRoute) backStack.add(BookmarksRoute)
	}
	OnScreenRequest(viewModel.navigation.versionsRequest) {
		if (backStack.lastOrNull() != VersionsRoute) backStack.add(VersionsRoute)
	}
	OnScreenRequest(viewModel.navigation.brailleExportRequest) {
		if (backStack.lastOrNull() != BrailleExportRoute) backStack.add(BrailleExportRoute)
	}
	NavDisplay(
		backStack = backStack,
		onBack = { backStack.removeLastOrNull() },
		entryProvider =
			entryProvider {
				entry<Main> {
					MainScreen(
						viewModel = viewModel,
						onItemClick = { navKey ->
							backStack.add(navKey)
						}
					)
				}
				entry<SettingsRoute> {
					SettingsScreen(
						viewModel = viewModel,
						onOpenSpeechDictionary = { backStack.add(SpeechDictionaryRoute) },
						onDismiss = { backStack.removeLastOrNull() }
					)
				}
				entry<SpeechDictionaryRoute> {
					SpeechDictionaryScreen(
						viewModel = viewModel,
						onDismiss = { backStack.removeLastOrNull() }
					)
				}
				entry<TocRoute> {
					TocScreen(
						viewModel = viewModel,
						onDismiss = { backStack.removeLastOrNull() }
					)
				}
				entry<AllDocumentsRoute> {
					AllDocumentsScreen(
						viewModel = viewModel,
						onDismiss = { backStack.removeLastOrNull() }
					)
				}
				entry<BookmarksRoute> {
					BookmarksScreen(
						viewModel = viewModel,
						onDismiss = { backStack.removeLastOrNull() }
					)
				}
				entry<VersionsRoute> {
					VersionsScreen(
						viewModel = viewModel,
						onDismiss = { backStack.removeLastOrNull() }
					)
				}
				entry<BrailleExportRoute> {
					BrailleExportScreen(
						exporter = viewModel.brailleExporter,
						onOpenCodes = { backStack.add(BrailleCodesRoute) },
						onDismiss = { backStack.remove(BrailleExportRoute) }
					)
				}
				entry<BrailleCodesRoute> {
					BrailleCodesScreen(
						exporter = viewModel.brailleExporter,
						onDismiss = { backStack.remove(BrailleCodesRoute) }
					)
				}
				entry<ElementsRoute> {
					ElementsScreen(
						viewModel = viewModel,
						onDismiss = { backStack.removeLastOrNull() }
					)
				}
			},
	)
	// Here rather than in a screen, so editing a note from the Bookmarks screen shows over it as well as over the reader.
	val noteTarget by viewModel.bookmarks.noteTarget.collectAsStateWithLifecycle()
	noteTarget?.let { BookmarkNoteDialog(viewModel.bookmarks, it) }
}

import SwiftUI

struct DocumentMenu: View {
	@Environment(AppViewModel.self) private var viewModel

	var body: some View {
		if viewModel.activeTab != nil {
			fullMenu
		} else {
			emptyMenu
		}
	}

	private var fullMenuAccessibilityBase: some View {
		fullMenuButton
			// TRANSLATORS: VoiceOver accessibility label for the "..." button that opens this document actions menu
			.accessibilityLabel(t("More options"))
			.accessibilityRemoveTraits(.isButton)
			.accessibilityAction(named: t("Settings")) { viewModel.navigation.showSettings = true }
			.accessibilityAction(named: t("Help")) { viewModel.openHelpDocument() }
			.accessibilityAction(named: t("Sleep Timer")) { viewModel.navigation.showSleepTimer = true }
			.accessibilityAction(named: t("Document Info")) { viewModel.navigation.showDocumentInfo = true }
	}

	private var fullMenu: some View {
		fullMenuAccessibilityBase
			.accessibilityAction(named: t("Go To")) { viewModel.navigation.showGoTo = true }
			.accessibilityAction(named: t("Find")) { viewModel.navigation.showFind = true }
			.accessibilityAction(named: t("Elements")) { viewModel.navigation.showElements = true }
			.accessibilityAction(named: t("Table of Contents")) { viewModel.navigation.showToc = true }
			.accessibilityAction(named: t("Bookmarks")) { viewModel.navigation.showBookmarks = true }
			.accessibilityActions {
				if speaksWithTts {
					Button(t("Speech for This Book")) { viewModel.navigation.showBookSpeech = true }
				}
			}
			.accessibilityActions {
				if !viewModel.reading.isAudioOnly {
					Button(toggleModeTitle) { viewModel.reading.toggleTextMode() }
				}
			}
			.accessibilityActions {
				if showsReadAloud {
					Button(readAloudTitle) { viewModel.reading.togglePlayPause() }
				}
			}
	}

	/// A recording reads itself, so voice settings mean nothing to it.
	private var speaksWithTts: Bool {
		!viewModel.reading.hasAudio
	}

	// Text mode has no reading bar, so this action starts reading aloud without reaching for the play button over the text.
	private var showsReadAloud: Bool {
		viewModel.reading.isTextMode && !viewModel.reading.isAudioOnly
	}

	// TRANSLATORS: VoiceOver action, and the label of the play button over the text, toggling text-to-speech playback; names what it does
	private var readAloudTitle: String {
		viewModel.reading.isPlayingNow ? t("Pause Read Aloud") : t("Read Aloud")
	}

	private var emptyMenu: some View {
		emptyMenuButton
			// TRANSLATORS: VoiceOver accessibility label for the "..." button that opens this document actions menu
			.accessibilityLabel(t("More options"))
			.accessibilityRemoveTraits(.isButton)
			.accessibilityAction(named: t("Settings")) { viewModel.navigation.showSettings = true }
			.accessibilityAction(named: t("Help")) { viewModel.openHelpDocument() }
	}

	// TRANSLATORS: VoiceOver action switching between listening to the book and reading its text; names the one it switches to, as the Listen and Read switch on the screen does
	private var toggleModeTitle: String {
		viewModel.reading.isTextMode ? t("Switch to Listening") : t("Switch to Reading")
	}

	private var fullMenuButton: some View {
		// Switching modes and reading aloud are on the screen itself, and what concerns every document is on the Open button, so this holds only finding your way and this book.
		Menu {
			// TRANSLATORS: Heading over the document actions menu's group of ways to move around the book: contents, elements, bookmarks, find and go to
			Section(t("Navigate")) {
				navigationItems
			}
			// TRANSLATORS: Heading over the document actions menu's group of things about the open book: its speech, the sleep timer, page layout, info and export
			Section(t("This Book")) {
				bookItems
			}
			Section {
				helpAndSettingsItems
			}
		} label: {
			Image(systemName: "ellipsis.circle")
		}
	}

	private var emptyMenuButton: some View {
		Menu {
			helpAndSettingsItems
		} label: {
			Image(systemName: "ellipsis.circle")
		}
	}

	@ViewBuilder private var navigationItems: some View {
		Button {
			viewModel.navigation.showToc = true
		} label: {
			// TRANSLATORS: Menu item to open the document's table of contents
			Label(t("Table of Contents"), systemImage: "list.bullet")
		}
		Button {
			viewModel.navigation.showElements = true
		} label: {
			// TRANSLATORS: Menu item to open the list of headings and links found in the document
			Label(t("Elements"), systemImage: "list.dash")
		}
		Button {
			viewModel.navigation.showBookmarks = true
		} label: {
			// TRANSLATORS: Menu item / accessibility action opening the list of the document's bookmarks and notes
			Label(t("Bookmarks"), systemImage: "bookmark")
		}
		Button {
			viewModel.navigation.showFind = true
		} label: {
			// TRANSLATORS: Menu item to open find-in-document search
			Label(t("Find"), systemImage: "magnifyingglass")
		}
		Button {
			viewModel.navigation.showGoTo = true
		} label: {
			// TRANSLATORS: Menu item to jump to a specific page, line, or percentage in the document
			Label(t("Go To..."), systemImage: "arrow.right.circle")
		}
	}

	@ViewBuilder private var bookItems: some View {
		if speaksWithTts {
			Button {
				viewModel.navigation.showBookSpeech = true
			} label: {
				Label(t("Speech for This Book"), systemImage: "person.wave.2")
			}
		}
		sleepTimerItem
		if let layout = viewModel.activeDocumentPageLayout {
			pageLayoutPicker(layout)
		}
		Button {
			viewModel.navigation.showDocumentInfo = true
		} label: {
			// TRANSLATORS: Menu item to show document metadata (title, author, format, etc.) and its word count
			Label(t("Document Info"), systemImage: "info.circle")
		}
		Button {
			viewModel.navigation.showExportDocument = true
		} label: {
			// TRANSLATORS: Menu item to save the current document in another file format
			Label(t("Export Document"), systemImage: "square.and.arrow.up")
		}
		.disabled(viewModel.supportedExportFormats.isEmpty)
	}

	private var sleepTimerItem: some View {
		Button {
			viewModel.navigation.showSleepTimer = true
		} label: {
			// TRANSLATORS: Menu item to open the sleep timer; the "(active)" variant is shown while a timer is currently counting down
			let title: String =
				viewModel.reading.sleepTimerRemaining != nil ? t("Sleep Timer (active)") : t("Sleep Timer")
			Label(title, systemImage: "timer")
		}
	}

	// Left out of the More options button's actions: its four choices would crowd the rotor, and the menu already says which one is selected.
	private func pageLayoutPicker(_ layout: PageLayout?) -> some View {
		Picker(selection: Binding(get: { layout }, set: { viewModel.setActiveDocumentPageLayout($0) })) {
			// TRANSLATORS: Item in the Page Layout submenu of the document actions menu: the open PDF or XPS document follows the page layout chosen for all documents in Settings
			Text(t("Same as Other Documents")).tag(PageLayout?.none)
			// TRANSLATORS: Item in the Page Layout submenu of the document actions menu: the open document's pages are read in the order the document gives, from its tags where it has them, with wrapped lines joined into paragraphs
			Text(t("Automatic")).tag(PageLayout?.some(.automatic))
			// TRANSLATORS: Item in the Page Layout submenu of the document actions menu: the open document's own reading order is ignored and the columns of each page are found from where the text sits, for documents read out of order
			Text(t("By Columns")).tag(PageLayout?.some(.columns))
			// TRANSLATORS: Item in the Page Layout submenu of the document actions menu: like By Columns, but every line is kept apart instead of joined into paragraphs, for code, poetry and lists of clauses
			Text(t("By Columns, Every Line Apart")).tag(PageLayout?.some(.lines))
		} label: {
			// TRANSLATORS: Submenu of the document actions menu choosing how the open PDF or XPS document's pages are put in reading order and paragraphs
			Label(t("Page Layout"), systemImage: "doc.text")
		}
		.pickerStyle(.menu)
	}

	@ViewBuilder private var helpAndSettingsItems: some View {
		Button {
			viewModel.openHelpDocument()
		} label: {
			// TRANSLATORS: Menu item to open the in-app help document
			Label(t("Help"), systemImage: "questionmark.circle")
		}
		Button {
			viewModel.navigation.showSettings = true
		} label: {
			// TRANSLATORS: Menu item to open the app's settings
			Label(t("Settings"), systemImage: "gear")
		}
	}
}

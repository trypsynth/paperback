import SwiftUI
import UniformTypeIdentifiers

struct ReaderView: View {
	@Environment(AppViewModel.self) private var viewModel

	var body: some View {
		@Bindable var navigation = viewModel.navigation
		return ZStack {
			mainContent
				.navigationTitle(viewModel.activeTab?.title ?? "Paperback")
				.navigationBarTitleDisplayMode(.inline)
				.toolbar { readerToolbar }
				.safeAreaInset(edge: .bottom) { bottomBar }
		}
		.safeAreaInset(edge: .top, spacing: 0) {
			VStack(spacing: 0) {
				if !viewModel.tabs.isEmpty {
					TabStripView().environment(viewModel)
				}
				// Under the tabs, so VoiceOver reaches it after the bar and the open books, just before what it switches.
				if viewModel.activeTab != nil, !viewModel.reading.isAudioOnly {
					ReadingModePicker()
						.environment(viewModel)
						.frame(maxWidth: 320)
						.padding(.horizontal, 16)
						.padding(.vertical, 8)
						.frame(maxWidth: .infinity)
						.background(.bar)
						.overlay(alignment: .bottom) { Divider() }
				}
			}
		}
		.navigationDestination(isPresented: $navigation.showToc) {
			TocView().environment(viewModel)
		}
		.navigationDestination(isPresented: $navigation.showFind) {
			FindView().environment(viewModel)
		}
		.sheet(isPresented: $navigation.showGoTo) {
			GoToSheet().environment(viewModel)
		}
		.sheet(isPresented: $navigation.showOpenFromURL) {
			OpenFromURLSheet().environment(viewModel)
		}
		.navigationDestination(isPresented: $navigation.showSettings) {
			SettingsView().environment(viewModel)
		}
		.navigationDestination(isPresented: $navigation.showRecents) {
			RecentDocumentsView().environment(viewModel)
		}
		// TRANSLATORS: Title of the alert dialog showing the current document's word count
		.alert(t("Word Count"), isPresented: $navigation.showWordCount) {
			// TRANSLATORS: Button dismissing the word count alert
			Button(t("OK"), role: .cancel) {}
		} message: {
			if let stats = viewModel.activeSession?.getStatsFfi() {
				// TRANSLATORS: The document's word count; {} is the number. Which of the three forms is used depends on the language's plural rule, and the "many" form's trailing character isn't a typo.
				let sentence = nt(
					t("This document contains {} word."),
					t("This document contains {} words."),
					t("This document contains {} words.⁣"),
					Int(stats.wordCount)
				)
				Text(sentence.replacingOccurrences(of: "{}", with: stats.wordCount.formatted()))
			}
		}
		.sheet(isPresented: $navigation.showDocumentInfo) {
			DocumentInfoSheet().environment(viewModel)
		}
		.navigationDestination(isPresented: $navigation.showExportDocument) {
			ExportDocumentSheet().environment(viewModel)
		}
		.navigationDestination(isPresented: $navigation.showSleepTimer) {
			SleepTimerView().environment(viewModel)
		}
		.navigationDestination(isPresented: $navigation.showBookSpeech) {
			BookSpeechView().environment(viewModel)
		}
		.navigationDestination(isPresented: $navigation.showElements) {
			ElementsView().environment(viewModel)
		}
		.navigationDestination(isPresented: $navigation.showBookmarks) {
			BookmarksView().environment(viewModel)
		}
		.sheet(item: $navigation.bookmarkNote) { target in
			BookmarkNoteSheet(target: target).environment(viewModel)
		}
		// TRANSLATORS: Title of the alert confirming removal of a bookmark that has a note
		.alert(
			t("Remove this bookmark and its note?"),
			isPresented: Binding(
				get: { viewModel.navigation.bookmarkRemoval != nil },
				set: { if !$0 { viewModel.navigation.bookmarkRemoval = nil } }
			)
		) {
			// TRANSLATORS: Button confirming removal of a bookmark and its note
			Button(t("Remove"), role: .destructive) {
				if let bookmark = viewModel.navigation.bookmarkRemoval {
					viewModel.reading.deleteBookmark(
						start: bookmark.start, end: bookmark.end, audioMs: bookmark.audioMs)
				}
			}
			Button(t("Cancel"), role: .cancel) {}
		} message: {
			Text(viewModel.navigation.bookmarkRemoval?.note ?? "")
		}
		.sheet(
			isPresented: Binding(
				get: { viewModel.navigation.passwordPromptUrl != nil },
				set: { if !$0 { viewModel.navigation.passwordPromptUrl = nil } }
			)
		) {
			PasswordSheet().environment(viewModel)
		}
		.fileImporter(
			isPresented: $navigation.showFilePicker,
			allowedContentTypes: [.item],
			allowsMultipleSelection: true
		) { result in
			guard case .success(let urls) = result else { return }
			if let first = urls.first { viewModel.rememberPickerFolder(of: first) }
			for url in urls {
				viewModel.openDocument(url: url)
			}
		}
		.fileDialogDefaultDirectory(viewModel.pickerFolder)
		// TRANSLATORS: Title of the alert shown when a document fails to open
		.alert(
			t("Open Error"),
			isPresented: Binding(
				get: { viewModel.debugMessage != nil },
				set: { if !$0 { viewModel.debugMessage = nil } }
			)
		) {
			// TRANSLATORS: Button dismissing the document-open-error alert
			Button(t("OK")) { viewModel.debugMessage = nil }
		} message: {
			Text(viewModel.debugMessage ?? "")
		}
	}

	@ViewBuilder
	private var mainContent: some View {
		if let tab = viewModel.activeTab {
			if viewModel.reading.showsText {
				TextModeView(tab: tab)
					.overlay(alignment: .bottomTrailing) {
						ReadAloudButton().environment(viewModel)
							.padding(.trailing, 20)
							.padding(.bottom, 12)
					}
			} else {
				TtsModeView()
			}
		} else {
			EmptyStateView(onOpenFile: { viewModel.navigation.showFilePicker = true })
		}
	}

	@ViewBuilder
	private var bottomBar: some View {
		if !viewModel.reading.showsText, viewModel.activeTab != nil {
			if #available(iOS 26, *) {
				// An inset Liquid Glass pill, to match Safari's bottom toolbar.
				TtsControlBar()
					.environment(viewModel)
					.glassEffect(.regular, in: RoundedRectangle(cornerRadius: 26))
					.padding(.horizontal, 12)
					.padding(.bottom, 8)
			} else {
				TtsControlBar()
					.environment(viewModel)
					.background {
						Rectangle()
							.fill(.bar)
							.ignoresSafeArea(edges: .bottom)
					}
			}
		}
	}

	@ToolbarContentBuilder
	private var readerToolbar: some ToolbarContent {
		ToolbarItemGroup(placement: .topBarTrailing) {
			if viewModel.activeTab != nil {
				BookmarkButton().environment(viewModel)
			}
			Button {
				viewModel.navigation.showFilePicker = true
			} label: {
				Image(systemName: "folder")
			}
			// TRANSLATORS: Accessibility label for the toolbar button that opens a file picker to choose a document
			.accessibilityLabel(t("Open Book"))
			.documentDataTransferMenu()
			DocumentMenu().environment(viewModel)
		}
	}
}

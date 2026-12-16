import SwiftUI
import UniformTypeIdentifiers

struct EmptyStateView: View {
	@Environment(AppViewModel.self) private var viewModel
	@Environment(\.colorSchemeContrast) private var systemContrast
	let onOpenFile: () -> Void
	@State private var locateTarget: RecentDocument? = nil

	var body: some View {
		VStack(spacing: 0) {
			emptyContent
			if !viewModel.recentDocuments.isEmpty {
				Divider()
				recentList
			}
		}
		.fileImporter(
			isPresented: Binding(get: { locateTarget != nil }, set: { if !$0 { locateTarget = nil } }),
			allowedContentTypes: [.item],
			allowsMultipleSelection: false
		) { result in
			defer { locateTarget = nil }
			guard case .success(let urls) = result, let newURL = urls.first, let target = locateTarget else { return }
			viewModel.rememberPickerFolder(of: newURL)
			viewModel.locateRecentDocument(target.url, at: newURL)
		}
		.fileDialogDefaultDirectory(viewModel.pickerFolder)
	}

	/// A first-time reader has no book on hand yet, so this says what Paperback does and offers one to try.
	@ViewBuilder private var emptyContent: some View {
		VStack(spacing: 20) {
			Image(systemName: "book.pages")
				.font(.system(size: 56, weight: .light))
				.foregroundStyle(.tint)
				.accessibilityHidden(true)
			VStack(spacing: 8) {
				// TRANSLATORS: Heading in the main reading area when no document is open
				Text(t("Read or listen to any book"))
					.font(.title2.weight(.semibold))
					.multilineTextAlignment(.center)
					.accessibilityAddTraits(.isHeader)
				// TRANSLATORS: Under the heading shown when no document is open, saying where books come from
				Text(
					t(
						"Open EPUB, PDF, Word and many more formats from Files, iCloud Drive, or any app that shares them."
					)
				)
				.font(.subheadline)
				.foregroundStyle(.secondary)
				.multilineTextAlignment(.center)
			}
			VStack(spacing: 12) {
				Button(action: onOpenFile) {
					// TRANSLATORS: Main button shown when no document is open, choosing a book to open
					Text(t("Open a Book"))
						.frame(maxWidth: .infinity)
						// White can't be read on the dark appearance's light accent.
						.foregroundStyle(Color("OnAccent"))
				}
				.buttonStyle(.borderedProminent)
				Button {
					viewModel.openSampleBook()
				} label: {
					// TRANSLATORS: Button shown when no document is open, opening the illustrated Alice's Adventures in Wonderland that comes with the app
					Text(t("Try a Sample Book"))
						.frame(maxWidth: .infinity)
				}
				.buttonStyle(.bordered)
				// TRANSLATORS: VoiceOver hint on the Try a Sample Book button
				.accessibilityHint(t("Opens Alice's Adventures in Wonderland, with its illustrations."))
			}
			.controlSize(.large)
			.frame(maxWidth: 320)
		}
		.padding(32)
		.frame(maxWidth: 520)
		.frame(maxWidth: .infinity, maxHeight: .infinity)
		.background {
			if viewModel.paperPage && !viewModel.highContrastText && systemContrast != .increased {
				Color("PaperPage").ignoresSafeArea()
			}
		}
	}

	private var recentList: some View {
		VStack(alignment: .leading, spacing: 0) {
			// TRANSLATORS: Heading above the short list of recently opened documents shown when no document is open
			Text(t("Recent Documents"))
				.font(.headline)
				.padding(.horizontal)
				.padding(.top, 12)
				.accessibilityAddTraits(.isHeader)
			ForEach(viewModel.recentDocuments.prefix(5)) { doc in
				RecentDocumentRow(
					doc: doc,
					showClosedStatus: false,
					onOpen: { viewModel.openDocument(url: doc.url) },
					onRemove: { viewModel.removeRecentDocument(url: doc.url) },
					onLocate: { locateTarget = doc }
				)
				.padding(.horizontal)
				Divider().padding(.leading)
			}
			// TRANSLATORS: Button below the short recent-documents preview that opens the full Recent Documents list
			Button(t("Show All")) { viewModel.navigation.showRecents = true }
				.padding()
		}
	}
}

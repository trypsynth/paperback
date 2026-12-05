import SwiftUI
import UniformTypeIdentifiers

extension UTType {
	fileprivate static let paperbackData = UTType(filenameExtension: "paperback") ?? .data
}

struct DocumentDataTransferMenu: ViewModifier {
	@Environment(AppViewModel.self) private var viewModel
	@State private var exportURL: URL? = nil
	@State private var showImportPicker = false
	@State private var resultMessage: String? = nil

	func body(content: Content) -> some View {
		if viewModel.activeTab != nil {
			withPickersAndFeedback(content)
				.accessibilityAction(named: t("Open from URL...")) { viewModel.navigation.showOpenFromURL = true }
				.accessibilityAction(named: t("Import Document Data")) { showImportPicker = true }
				.accessibilityAction(named: t("Export Document Data")) { beginExport() }
		} else {
			withPickersAndFeedback(content)
				.accessibilityAction(named: t("Open from URL...")) { viewModel.navigation.showOpenFromURL = true }
		}
	}

	private func withPickersAndFeedback(_ content: Content) -> some View {
		content
			.contextMenu {
				Button {
					viewModel.navigation.showOpenFromURL = true
				} label: {
					Label(t("Open from URL..."), systemImage: "link")
				}
				Button {
					beginExport()
				} label: {
					// TRANSLATORS: Long-press menu item to export a document's saved settings and bookmarks to a .paperback file
					Label(t("Export Document Data"), systemImage: "square.and.arrow.up")
				}
				.disabled(viewModel.activeTab == nil)
				Button {
					showImportPicker = true
				} label: {
					// TRANSLATORS: Long-press menu item to import a document's saved settings and bookmarks from a .paperback file
					Label(t("Import Document Data"), systemImage: "square.and.arrow.down")
				}
				.disabled(viewModel.activeTab == nil)
			}
			.shareSheet(for: $exportURL)
			.fileImporter(
				isPresented: $showImportPicker,
				allowedContentTypes: [.paperbackData],
				allowsMultipleSelection: false
			) { result in
				switch result {
				case .success(let urls):
					if let url = urls.first { viewModel.rememberPickerFolder(of: url) }
					if let url = urls.first, viewModel.importActiveDocumentSettings(from: url) {
						// TRANSLATORS: Confirmation shown after importing a document's settings and bookmarks from a .paperback file
						resultMessage = t("Settings imported")
					} else {
						// TRANSLATORS: Message shown when importing a document's settings and bookmarks from a .paperback file fails
						resultMessage = t("Failed to import settings")
					}
				case .failure:
					// TRANSLATORS: Message shown when importing a document's settings and bookmarks from a .paperback file fails
					resultMessage = t("Failed to import settings")
				}
			}
			.fileDialogDefaultDirectory(viewModel.pickerFolder)
			// TRANSLATORS: Title of the alert reporting the result of importing/exporting a document's settings and bookmarks
			.alert(
				t("Document Data"),
				isPresented: Binding(
					get: { resultMessage != nil },
					set: { if !$0 { resultMessage = nil } }
				)
			) {
				// TRANSLATORS: OK button dismissing the document import/export result alert
				Button(t("OK")) { resultMessage = nil }
			} message: {
				Text(resultMessage ?? "")
			}
	}

	private func beginExport() {
		exportURL = viewModel.exportActiveDocumentSettings()
		if exportURL == nil {
			// TRANSLATORS: Message shown when exporting a document's settings and bookmarks to a .paperback file fails
			resultMessage = t("Failed to export settings")
		}
	}
}

extension View {
	func documentDataTransferMenu() -> some View {
		modifier(DocumentDataTransferMenu())
	}
}

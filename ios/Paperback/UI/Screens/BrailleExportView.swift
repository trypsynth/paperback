import SwiftUI
import UIKit

private let cellsPerLineRange = 10...100
private let linesPerPageRange = 5...100

/// Asks what a braille file of the active document needs, and shares it.
struct BrailleExportView: View {
	let format: BrailleFormat
	@Environment(AppViewModel.self) private var viewModel
	/// Nil until the screen appears.
	@State private var choices: BrailleExportChoices?
	@State private var tables: [BrailleTableFfi] = []
	@State private var isExporting = false
	@State private var missing: BookDetail?
	@State private var failed = false
	@State private var doubtful: ExportedBraille?
	@State private var exportURL: URL?
	@FocusState private var focused: BookDetail?

	var body: some View {
		Form {
			if let choices = Binding($choices) {
				if !tables.isEmpty {
					Section { codeRow(choices.table) }
				}
				switch format {
				case .brf: pageSize(choices)
				case .ebraille: details(choices.details)
				}
				Section { exportButton }
			}
		}
		.navigationTitle(title)
		.navigationBarTitleDisplayMode(.inline)
		.onAppear {
			guard choices == nil else { return }
			tables = viewModel.brailleTables(for: format)
			choices = viewModel.brailleExportChoices(for: format)
		}
		.shareSheet(for: $exportURL) { viewModel.navigation.showExportDocument = false }
		.alert(title, isPresented: isPresent($missing), presenting: missing) { detail in
			Button(t("OK")) { focused = detail }
		} message: { detail in
			Text(message(for: detail))
		}
		.alert(title, isPresented: $failed) {
			Button(t("OK")) { failed = false }
		} message: {
			Text(t("Failed to export document"))
		}
		.alert(title, isPresented: isPresent($doubtful), presenting: doubtful) { export in
			Button(t("Export")) { exportURL = export.url }
			Button(t("Cancel"), role: .cancel) {}
		} message: { _ in
			// TRANSLATORS: Question asked when the braille code chosen for exporting a document has no braille for many of its letters, as when an English code is chosen for a Russian book. Cancel goes back to choose another code.
			Text(
				t(
					"This braille code has no braille for many of the letters in this document, so they would be exported as full cells. It may be for another language. Export anyway?"
				))
		}
	}

	private var title: String {
		switch format {
		// TRANSLATORS: Title of the screen for exporting a document to braille
		case .brf: return t("Export to Braille")
		// TRANSLATORS: Title of the screen for exporting a document to eBraille, the DAISY Consortium's format for braille books. "eBraille" is its name
		case .ebraille: return t("Export to eBraille")
		}
	}

	private func codeRow(_ table: Binding<String>) -> some View {
		NavigationLink {
			BrailleCodesView(tables: tables, selected: table)
		} label: {
			LabeledContent {
				Text(tables.first { $0.fileName == table.wrappedValue }?.label ?? "")
			} label: {
				// TRANSLATORS: Label for the choice of the braille code, such as Unified English Braille, that a document is exported in
				Text(t("Braille code"))
			}
		}
	}

	private func pageSize(_ choices: Binding<BrailleExportChoices>) -> some View {
		Section {
			// TRANSLATORS: Label for how many braille cells fit on a line of the page or the braille display, when exporting a document to braille
			sizeRow(t("Cells per line"), choices.cellsPerLine, in: cellsPerLineRange)
			// TRANSLATORS: Label for how many lines of braille fit on a page, when exporting a document to braille
			sizeRow(t("Lines per page"), choices.linesPerPage, in: linesPerPageRange)
		}
	}

	private func sizeRow(_ label: String, _ size: Binding<UInt32>, in range: ClosedRange<Int>) -> some View {
		let number = Binding<Int>(get: { Int(size.wrappedValue) }, set: { size.wrappedValue = UInt32($0) })
		return Stepper(value: number, in: range) {
			LabeledContent(label) { Text("\(number.wrappedValue)").monospacedDigit() }
		}
		.adjustableStepper(
			label: label, value: "\(number.wrappedValue)", number: number, in: range, step: 1)
	}

	@ViewBuilder
	private func details(_ details: Binding<BookDetails>) -> some View {
		Section {
			detailField(.title, t("Title"), details.title)
			detailField(.author, t("Author"), details.author)
			// TRANSLATORS: Label for the field with the copyright date of the book being exported to eBraille, which is a year or a full date
			detailField(.copyrightDate, t("Copyright year or date"), details.copyrightDate)
				.keyboardType(.numbersAndPunctuation)
			// TRANSLATORS: Label for the field with the person or organization making the braille, when exporting a document to eBraille
			detailField(.producer, t("Braille made by"), details.producer)
			// TRANSLATORS: Checkbox on the screen for exporting to eBraille. Unchecked, the exported file says it holds only part of the book
			Toggle(t("This is the whole book"), isOn: details.isComplete)
		}
	}

	/// The label stays beside what is typed, as a placeholder alone would be gone from fields that start filled in.
	private func detailField(_ detail: BookDetail, _ label: String, _ text: Binding<String>) -> some View {
		LabeledContent {
			TextField(label, text: text)
				.multilineTextAlignment(.trailing)
				.autocorrectionDisabled()
				.textInputAutocapitalization(.words)
				.focused($focused, equals: detail)
				.accessibilityLabel(label)
		} label: {
			Text(label).accessibilityHidden(true)
		}
	}

	private var exportButton: some View {
		Button {
			export()
		} label: {
			HStack {
				// TRANSLATORS: Button that makes the braille file and goes on to sharing or saving it
				Text(t("Export"))
				if isExporting {
					Spacer()
					ProgressView().accessibilityHidden(true)
				}
			}
		}
		.disabled(isExporting)
	}

	private func message(for detail: BookDetail) -> String {
		switch detail {
		// TRANSLATORS: Error shown when exporting to eBraille without a title for the book
		case .title: return t("Enter the book's title.")
		// TRANSLATORS: Error shown when exporting to eBraille without an author for the book
		case .author: return t("Enter the book's author.")
		// TRANSLATORS: Error shown when exporting to eBraille without a copyright date, or with one that isn't a year or a full date
		case .copyrightDate:
			return t("Enter the book's copyright date as a year, like 2004, or a date, like 2004-10-31.")
		// TRANSLATORS: Error shown when exporting to eBraille without saying who is making the braille
		case .producer: return t("Enter who is making the braille, such as your name.")
		}
	}

	private func export() {
		guard let choices else { return }
		if format == .ebraille, let detail = missingBookDetail(details: choices.details) {
			missing = detail
			return
		}
		isExporting = true
		// TRANSLATORS: Announced while a document is being exported to braille, which can take a few seconds
		UIAccessibility.post(notification: .announcement, argument: t("Exporting..."))
		Task {
			let export = await viewModel.exportActiveDocument(as: format, with: choices)
			isExporting = false
			guard let export else {
				failed = true
				return
			}
			if export.isWrongTable { doubtful = export } else { exportURL = export.url }
		}
	}

	private func isPresent<Value: Sendable>(_ value: Binding<Value?>) -> Binding<Bool> {
		Binding(get: { value.wrappedValue != nil }, set: { if !$0 { value.wrappedValue = nil } })
	}
}

/// The braille codes, with a search, since there are more than a hundred.
struct BrailleCodesView: View {
	let tables: [BrailleTableFfi]
	@Binding var selected: String
	@Environment(\.dismiss) private var dismiss
	@State private var query = ""

	var body: some View {
		let shown = matchingTables(tables, query)
		ScrollViewReader { proxy in
			List(shown, id: \.fileName) { table in row(table) }
				.onAppear { proxy.scrollTo(selected, anchor: .center) }
		}
		.overlay {
			if shown.isEmpty {
				// TRANSLATORS: Shown and announced when no braille code has the typed words in its name
				Text(t("No braille codes found.")).foregroundStyle(.secondary)
			}
		}
		.onChange(of: shown.isEmpty) { _, isEmpty in
			guard isEmpty else { return }
			UIAccessibility.post(notification: .announcement, argument: t("No braille codes found."))
		}
		// TRANSLATORS: Label of the field that narrows the list of braille codes to those with the typed words in their names
		.searchable(text: $query, placement: .navigationBarDrawer(displayMode: .always), prompt: t("Search"))
		.navigationTitle(t("Braille code"))
		.navigationBarTitleDisplayMode(.inline)
	}

	private func row(_ table: BrailleTableFfi) -> some View {
		let isSelected = table.fileName == selected
		return Button {
			selected = table.fileName
			dismiss()
		} label: {
			HStack {
				Text(table.label)
				Spacer()
				if isSelected {
					Image(systemName: "checkmark")
						.foregroundStyle(.tint)
						.accessibilityHidden(true)
				}
			}
			.contentShape(Rectangle())
		}
		.buttonStyle(.plain)
		.accessibilityAddTraits(isSelected ? .isSelected : [])
	}
}

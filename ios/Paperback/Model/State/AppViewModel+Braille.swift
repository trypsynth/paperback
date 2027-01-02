import Foundation

/// A document exported to braille, in a file the share sheet can read.
struct ExportedBraille: Sendable {
	let url: URL
	/// Whether the code has no braille for so much of the document that it is likely for another language.
	let isWrongTable: Bool
}

extension BrailleFormat {
	var fileExtension: String {
		switch self {
		case .brf: return "brf"
		case .ebraille: return "ebrl"
		}
	}
}

/// Exporting the active document to braille.
extension AppViewModel {
	/// An audio-only book has no text to put in braille.
	var canExportBraille: Bool { activeSession != nil && !reading.isAudioOnly }

	/// What was chosen last, and what the document says of itself.
	func brailleExportChoices(for format: BrailleFormat) -> BrailleExportChoices? {
		activeSession.map { configManager.brailleExportChoices(format: format, session: $0) }
	}

	/// The codes to choose from; none when the document is in braille already and keeps it.
	func brailleTables(for format: BrailleFormat) -> [BrailleTableFfi] {
		guard activeSession?.asksForBrailleTable(format: format) == true else { return [] }
		return brailleExportTables(format: format)
	}

	/// Nil when the document couldn't be exported. Translated off the main thread, since a long book takes a few seconds.
	func exportActiveDocument(as format: BrailleFormat, with choices: BrailleExportChoices) async -> ExportedBraille? {
		guard let tab = activeTab, let session = tab.session else { return nil }
		configManager.rememberBrailleExport(format: format, choices: choices, session: session)
		configManager.flush()
		let url = FileManager.default.temporaryDirectory
			.appendingPathComponent(tab.url.deletingPathExtension().lastPathComponent)
			.appendingPathExtension(format.fileExtension)
		return await Task.detached {
			do {
				let export = try session.exportBrailleFfi(format: format, choices: choices)
				try export.bytes.write(to: url, options: .atomic)
				return ExportedBraille(url: url, isWrongTable: export.isWrongTable)
			} catch {
				return nil
			}
		}.value
	}
}

/// Those of `tables` whose names have every word of `query` in them, in any order.
func matchingTables(_ tables: [BrailleTableFfi], _ query: String) -> [BrailleTableFfi] {
	let words = query.split(separator: " ")
	return tables.filter { table in words.allSatisfy { table.label.localizedCaseInsensitiveContains($0) } }
}

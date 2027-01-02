import SwiftUI

struct TextModeView: View {
	@Environment(AppViewModel.self) private var viewModel
	@Environment(\.colorSchemeContrast) private var systemContrast
	let tab: DocumentTab

	var body: some View {
		if let model = viewModel.bookModel(for: tab) {
			ReadingScreen(
				model: model, reading: viewModel.reading,
				onVersionStep: { [weak viewModel] forward in
					viewModel?.stepVersionAloud(forward: forward, isFlick: true) ?? false
				},
				style: ReadingStyle(
					scalePercent: viewModel.textScalePercent, lineSpacingChoice: viewModel.lineSpacingChoice,
					paragraphSpacingChoice: viewModel.paragraphSpacingChoice,
					alignmentChoice: viewModel.textAlignmentChoice, highContrast: viewModel.highContrastText,
					serif: viewModel.readingFontChoice == 1, paper: viewModel.paperPage)
			)
			// A document read again with a new page layout or in another version gets a new model, which needs a new reading screen.
			.id(ObjectIdentifier(model))
			// The page's colour carries on under the home indicator rather than stopping at a white strip.
			.background {
				if viewModel.paperPage && !viewModel.highContrastText && systemContrast != .increased {
					Color("PaperPage").ignoresSafeArea()
				}
			}
		} else {
			Text(t("No document is open."))
				.padding()
				.foregroundStyle(.secondary)
		}
	}
}

private struct ReadingScreen: UIViewControllerRepresentable {
	let model: BookModel
	let reading: ReadingController
	let onVersionStep: (Bool) -> Bool
	let style: ReadingStyle

	func makeUIViewController(context: Context) -> ReadingViewController {
		let controller = ReadingViewController(model: model, position: reading.ttsPosition)
		controller.bookView.style = style
		controller.onPositionChange = { [weak reading] position in
			reading?.textModeMoved(to: position)
		}
		reading.onTextModeJump = { [weak controller] position in
			controller?.jump(toPosition: position)
		}
		reading.onTextModeFollow = { [weak controller] position in
			controller?.follow(position: position)
		}
		let bookView = controller.bookView
		bookView.onVersionStep = onVersionStep
		bookView.bookmarkUnits = { [weak reading, weak model] in
			guard let reading, let model else { return [] }
			return reading.bookmarkUnits(in: model)
		}
		bookView.bookmarkValue = { [weak reading, weak model] unit in
			guard let reading, let model else { return nil }
			return reading.bookmarkValue(forUnit: unit, in: model)
		}
		bookView.bookmarkActions = { [weak reading, weak model] unit in
			guard let reading, let model else { return [] }
			return reading.bookmarkActions(forUnit: unit, in: model)
		}
		bookView.hasSearch = { [weak reading] in
			reading?.hasActiveSearch ?? false
		}
		bookView.findStop = { [weak reading, weak model] unit, forward in
			guard let reading, let model else { return nil }
			return reading.findUnit(from: unit, forward: forward, in: model)
		}
		return controller
	}

	func updateUIViewController(_ controller: ReadingViewController, context: Context) {
		controller.bookView.style = style
	}
}

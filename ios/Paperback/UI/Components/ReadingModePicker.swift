import SwiftUI

/// Listening and reading the text side by side under the tabs, so it is plain which one is showing and how to get to the other.
struct ReadingModePicker: View {
	@Environment(AppViewModel.self) private var viewModel

	var body: some View {
		Picker(
			// TRANSLATORS: VoiceOver label for the control at the top of the reading screen that switches between listening to the book and reading its text
			t("Reading mode"),
			selection: Binding(
				get: { viewModel.reading.isTextMode },
				set: { viewModel.reading.isTextMode = $0 }
			)
		) {
			// TRANSLATORS: One side of the switch at the top of the reading screen: hear the book read aloud a passage at a time, with playback controls
			Text(t("Listen")).tag(false)
			// TRANSLATORS: One side of the switch at the top of the reading screen: see the book's whole text and scroll through it
			Text(t("Read")).tag(true)
		}
		.pickerStyle(.segmented)
	}
}

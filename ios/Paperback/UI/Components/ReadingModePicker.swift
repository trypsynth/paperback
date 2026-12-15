import SwiftUI

/// Listening and reading the text side by side in the navigation bar, so it is plain which one is showing and how to get to the other.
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
		.fixedSize()
	}
}

/// Reading the text has no playback bar, so this starts and stops reading aloud from where the reader is without going back to Listen.
struct ReadAloudButton: View {
	@Environment(AppViewModel.self) private var viewModel

	var body: some View {
		let playing = viewModel.reading.isPlayingNow
		Button {
			viewModel.reading.togglePlayPause()
		} label: {
			Image(systemName: playing ? "pause.fill" : "play.fill")
				.font(.title2)
				.foregroundStyle(.white)
				.frame(width: 56, height: 56)
				.background(Circle().fill(.tint))
				.shadow(color: .black.opacity(0.2), radius: 6, y: 2)
		}
		.buttonStyle(.plain)
		// TRANSLATORS: VoiceOver label for the round button over the text that starts or pauses reading aloud; names what tapping it does
		.accessibilityLabel(playing ? t("Pause Read Aloud") : t("Read Aloud"))
	}
}

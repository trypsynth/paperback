import SwiftUI

struct TtsModeView: View {
	@Environment(AppViewModel.self) private var viewModel
	@Environment(\.colorSchemeContrast) private var systemContrast

	var body: some View {
		VStack(spacing: 16) {
			if let chapter = chapterTitle {
				Text(chapter)
					.font(.subheadline.weight(.semibold))
					.foregroundStyle(.secondary)
					.lineLimit(1)
					.padding(.horizontal, 4)
					.accessibilityAddTraits(.isHeader)
			}
			Spacer(minLength: 0)
			passage
			Spacer(minLength: 0)
			if let lineText = positionLine {
				Text(lineText)
					.font(.caption)
					.foregroundStyle(.secondary)
					.lineLimit(1)
					// The text above is the real content, so VoiceOver reading both would say the same words twice.
					.accessibilityHidden(true)
			}
			if let note = viewModel.reading.bookmarkHere?.note, !note.isEmpty {
				noteCard(note)
			}
			VersionControl()
			// A recording moves on between the clip changes the view is told about, so its share is read again every second while it plays.
			TimelineView(.periodic(from: .now, by: 1)) { _ in
				let reading = viewModel.reading
				if let percent = reading.progressPercent() {
					ProgressScrubber(reading: reading, percent: percent)
				}
			}
			if let remaining = viewModel.reading.sleepTimerRemaining {
				Text(String(format: "Sleep timer: %d:%02d", remaining / 60, remaining % 60))
					.font(.caption)
					.foregroundStyle(.secondary)
			}
		}
		.padding(.horizontal, 20)
		.padding(.top, 12)
		.padding(.bottom, 8)
		.frame(maxWidth: .infinity, maxHeight: .infinity)
		// The same page as Read's, so switching modes doesn't flash from paper to white.
		.background {
			if viewModel.paperPage && !viewModel.highContrastText && systemContrast != .increased {
				Color("PaperPage").ignoresSafeArea()
			}
		}
	}

	/// The passage being read, in a card as tall as it needs, which scrolls once it is taller than the room there is.
	private var passage: some View {
		ViewThatFits(in: .vertical) {
			passageCard
			ScrollView { passageCard }
				.clipShape(RoundedRectangle(cornerRadius: 20, style: .continuous))
		}
		// On an iPad or a phone on its side, a comfortable line rather than one across the whole screen.
		.frame(maxWidth: 680)
	}

	private var passageCard: some View {
		Group {
			if viewModel.reading.currentSegmentText.isEmpty {
				// TRANSLATORS: Placeholder shown in the read-aloud view before the user has started playback
				Text(t("Press play to start listening."))
					.foregroundStyle(.secondary)
					.frame(maxWidth: .infinity)
			} else {
				Text(viewModel.reading.currentSegmentText)
					// Larger than in Read, since one passage has the screen to itself.
					.readabilityStyle(viewModel, emphasis: 1.3)
			}
		}
		.padding(20)
		.readingBackground(viewModel)
		.background(Color("PassageCard"))
		.clipShape(RoundedRectangle(cornerRadius: 20, style: .continuous))
	}

	/// The chapter being read, as the screen's heading.
	private var chapterTitle: String? {
		let title = viewModel.reading.chapterProgress()?.title.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
		return title.isEmpty ? nil : title
	}

	private func noteCard(_ note: String) -> some View {
		Button {
			viewModel.navigation.bookmarkNote = viewModel.reading.noteTargetHere()
		} label: {
			Label(note, systemImage: "note.text")
				.font(.callout)
				.lineLimit(4)
				.frame(maxWidth: .infinity, alignment: .leading)
				.padding(12)
				.background(Color.accentColor.opacity(0.12), in: RoundedRectangle(cornerRadius: 10))
		}
		.buttonStyle(.plain)
		// TRANSLATORS: VoiceOver label for the note shown under the passage being read; {} is the note's text
		.accessibilityLabel(t("Note: {}").replacingOccurrences(of: "{}", with: note))
		// TRANSLATORS: VoiceOver hint on the note shown under the passage being read
		.accessibilityHint(t("Double-tap to edit."))
	}

	/// Nil when the spoken text or the heading already has it, as in a one-line paragraph or a chapter's title line, so the same words don't appear twice (#1504).
	private var positionLine: String? {
		guard let session = viewModel.activeSession else { return nil }
		let line = session.getLineText(position: viewModel.reading.ttsPosition)
			.trimmingCharacters(in: .whitespacesAndNewlines)
		if line.isEmpty || line == chapterTitle || viewModel.reading.currentSegmentText.contains(line) {
			return nil
		}
		return line
	}
}

/// How far through the book, which a drag or a VoiceOver swipe moves: a swipe goes a percent at a time.
private struct ProgressScrubber: View {
	let reading: ReadingController
	let percent: Int
	/// Where a drag has got to, applied when the finger lifts so the book isn't sought on every step of it.
	@State private var dragging: Double?

	/// The slider is labelled Book progress, so the bare percentage says the rest.
	private var through: String {
		"\(dragging.map { Int($0) } ?? percent)%"
	}

	var body: some View {
		let time = reading.audioTimeText()
		let chapter = reading.chapterProgress().map(chapterLineText)
		VStack(spacing: 8) {
			Slider(
				value: Binding(get: { dragging ?? Double(percent) }, set: { dragging = $0 }),
				in: 0...100,
				step: 1
			) { editing in
				guard !editing, let target = dragging else { return }
				dragging = nil
				reading.scrubToPercent(Int(target))
			}
			// TRANSLATORS: VoiceOver label for the Listen screen's slider showing, and moving, how far through the book the reader is
			.accessibilityLabel(t("Book progress"))
			// The chapter's line is in the value rather than a stop of its own, so it costs VoiceOver no extra swipe.
			.accessibilityValue([through, time, chapter].compactMap { $0 }.joined(separator: ", "))
			.accessibilityAdjustableAction { direction in
				switch direction {
				case .increment: step(by: 1)
				case .decrement: step(by: -1)
				@unknown default: break
				}
			}
			Text([through, time].compactMap { $0 }.joined(separator: " · "))
				.font(.caption)
				.foregroundStyle(.secondary)
				.monospacedDigit()
				// The slider's value says the same.
				.accessibilityHidden(true)
			if let chapter {
				Text(chapter)
					.font(.caption)
					.foregroundStyle(.secondary)
					.monospacedDigit()
					.lineLimit(1)
					// The slider's value says the same.
					.accessibilityHidden(true)
			}
		}
	}

	/// A percent's place can round back to the percent it came from, so this goes on a little further until the book has moved.
	private func step(by delta: Int) {
		for distance in 1...3 {
			let target = percent + delta * distance
			guard (0...100).contains(target) else { return }
			reading.scrubToPercent(target)
			if let now = reading.progressPercent(), now != percent { return }
		}
	}
}

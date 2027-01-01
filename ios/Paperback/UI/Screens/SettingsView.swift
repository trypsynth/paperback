import AVFoundation
import SwiftUI

let speechSampleText = t("This is a sample of the current voice and speed settings.")

/// The voice row's name for a voice, nil being the system's default.
func voiceName(_ identifier: String?, in voices: [AVSpeechSynthesisVoice]) -> String {
	guard let identifier, let voice = voices.first(where: { $0.identifier == identifier }) else { return t("Default") }
	return voice.name
}

/// A percent with a slider under it, read by a screen reader as one adjustable value that a swipe moves a percent at a time. There are no presets to pick from here, since a double-tap on a value that is swiped gave a short list of numbers nobody asked for.
private struct SpeechPercentRow: View {
	let title: String
	let accessibilityTitle: String
	@Binding var percent: Int
	let slider: Slider<EmptyView, EmptyView>

	var body: some View {
		VStack(alignment: .leading, spacing: 4) {
			HStack {
				Text(title)
				Spacer()
				Text("\(percent)%")
					.foregroundStyle(.secondary)
					.monospacedDigit()
			}
			slider
		}
		.accessibilityElement(children: .ignore)
		// Otherwise a double-tap lands on the slider's middle and sets it to half.
		.accessibilityAction {}
		.accessibilityLabel(accessibilityTitle)
		.accessibilityValue("\(percent)%")
		.accessibilityAdjustableAction { direction in
			switch direction {
			case .increment: percent += speechPercentStep
			case .decrement: percent -= speechPercentStep
			@unknown default: break
			}
		}
	}
}

struct SpeechRateRow: View {
	@Binding var rate: Float

	var body: some View {
		SpeechPercentRow(
			// TRANSLATORS: Label above the speech rate slider
			title: t("Rate"),
			// TRANSLATORS: VoiceOver accessibility label for the speech rate control in Settings
			accessibilityTitle: t("Speech Rate"),
			percent: Binding(get: { percentForSpeechRate(rate) }, set: { rate = speechRateForPercent($0) }),
			slider: Slider(
				value: $rate,
				in: AVSpeechUtteranceMinimumSpeechRate...AVSpeechUtteranceMaximumSpeechRate,
				step: (AVSpeechUtteranceMaximumSpeechRate - AVSpeechUtteranceMinimumSpeechRate) / 100
			)
		)
	}
}

struct SpeechPitchRow: View {
	@Binding var pitch: Float

	var body: some View {
		SpeechPercentRow(
			// TRANSLATORS: Label above the speech pitch slider
			title: t("Pitch"),
			// TRANSLATORS: VoiceOver accessibility label for the pitch control in Settings
			accessibilityTitle: t("Pitch"),
			percent: Binding(get: { percentForPitch(pitch) }, set: { pitch = pitchForPercent($0) }),
			slider: Slider(
				value: $pitch,
				in: pitchRange,
				step: (pitchRange.upperBound - pitchRange.lowerBound) / 100
			)
		)
	}
}

private struct TtsSettingsSection<VoiceDestination: View>: View {
	@Bindable var ttsManager: TtsManager
	let voiceName: String
	@Binding var rate: Float
	@Binding var pitch: Float
	@Binding var stopAfterFindMatch: Bool
	let onPlaySample: () -> Void
	@ViewBuilder let voiceDestination: () -> VoiceDestination

	private var paragraphPauseLabel: String {
		// TRANSLATORS: Value of the paragraph pause setting; {} is a number of milliseconds
		t("{} ms").replacingOccurrences(of: "{}", with: "\(ttsManager.paragraphPauseMs)")
	}

	var body: some View {
		// TRANSLATORS: Section header in Settings grouping text-to-speech voice/rate/pitch controls
		Section(t("Text to Speech")) {
			NavigationLink {
				voiceDestination()
			} label: {
				HStack {
					// TRANSLATORS: Row label for the current TTS voice, navigates to the voice picker
					Text(t("Voice"))
					Spacer()
					Text(voiceName)
						.foregroundStyle(.secondary)
						.lineLimit(1)
				}
			}
			SpeechRateRow(rate: $rate)
			SpeechPitchRow(pitch: $pitch)
			Stepper(
				value: $ttsManager.paragraphPauseMs,
				in: paragraphPauseRangeMs,
				step: paragraphPauseStepMs
			) {
				HStack {
					// TRANSLATORS: Row label for the setting that adds silence between paragraphs when reading aloud
					Text(t("Paragraph Pause"))
					Spacer()
					Text(paragraphPauseLabel)
						.foregroundStyle(.secondary)
						.monospacedDigit()
				}
			}
			.adjustableStepper(
				label: t("Paragraph Pause"), value: paragraphPauseLabel, number: $ttsManager.paragraphPauseMs,
				in: paragraphPauseRangeMs, step: paragraphPauseStepMs)
			Toggle(isOn: $stopAfterFindMatch) {
				// TRANSLATORS: Toggle controlling whether TTS stops after the paragraph containing a Find match while Find is the navigation unit
				Text(t("Stop reading after search matches"))
				// TRANSLATORS: Explanation of the Find playback setting; turning it off lets reading continue without changing the navigation unit
				Text(t("Turn off to continue reading while navigating by search matches."))
			}
			// The explanation is a hint, so it isn't read as part of the name, and is skipped by a swipe that is only looking for settings.
			.accessibilityLabel(t("Stop reading after search matches"))
			.accessibilityHint(t("Turn off to continue reading while navigating by search matches."))
			NavigationLink {
				SpeechDictionaryView()
			} label: {
				// TRANSLATORS: Row label navigating to the custom speech pronunciation dictionary
				Text(t("Speech Dictionary"))
			}
			Button(action: onPlaySample) {
				// TRANSLATORS: Button that reads a sample sentence aloud using the current voice/rate/pitch settings
				Label(t("Play Sample"), systemImage: "play.circle")
			}
		}
	}
}

private let textScaleRangePercent = 70...300
private let textScaleStepPercent = 10

private struct ReadabilitySettingsSection: View {
	@Bindable var viewModel: AppViewModel

	var body: some View {
		// TRANSLATORS: Section header in Settings grouping controls for how document text is displayed
		Section(t("Readability")) {
			Stepper(value: $viewModel.textScalePercent, in: textScaleRangePercent, step: textScaleStepPercent) {
				HStack {
					// TRANSLATORS: Row label for the control that scales the size of document text
					Text(t("Text Size"))
					Spacer()
					Text("\(viewModel.textScalePercent)%")
						.foregroundStyle(.secondary)
						.monospacedDigit()
				}
			}
			.adjustableStepper(
				label: t("Text Size"), value: "\(viewModel.textScalePercent)%", number: $viewModel.textScalePercent,
				in: textScaleRangePercent, step: textScaleStepPercent)
			// TRANSLATORS: Label for the picker choosing how much space sits between lines of text
			Picker(t("Line Spacing"), selection: $viewModel.lineSpacingChoice) {
				// TRANSLATORS: Default spacing option, shown in the line and paragraph spacing pickers
				Text(t("Normal")).tag(0)
				// TRANSLATORS: 1.5x line spacing option
				Text(t("1.5\u{00d7}")).tag(1)
				// TRANSLATORS: Double line spacing option
				Text(t("Double")).tag(2)
			}
			.menuPickerTraits()
			// TRANSLATORS: Label for the picker choosing how much space sits between paragraphs
			Picker(t("Paragraph Spacing"), selection: $viewModel.paragraphSpacingChoice) {
				Text(t("Normal")).tag(0)
				// TRANSLATORS: Relaxed paragraph spacing option
				Text(t("Relaxed")).tag(1)
				// TRANSLATORS: Wide paragraph spacing option
				Text(t("Wide")).tag(2)
			}
			.menuPickerTraits()
			// TRANSLATORS: Label for the picker choosing the typeface of book text
			Picker(t("Font"), selection: $viewModel.readingFontChoice) {
				// TRANSLATORS: Font option using the phone's own sans-serif typeface
				Text(t("System")).tag(0)
				// TRANSLATORS: Font option using a serif typeface, as printed books do
				Text(t("Serif")).tag(1)
			}
			.menuPickerTraits()
			// TRANSLATORS: Toggle that gives the reading page a warm, paper-like tone in place of plain white or black
			Toggle(t("Paper Page"), isOn: $viewModel.paperPage)
			// TRANSLATORS: Label for the picker choosing whether the app follows the system light/dark setting or is pinned to one of them
			Picker(t("Appearance"), selection: $viewModel.appearanceChoice) {
				// TRANSLATORS: Appearance option following the phone's own light/dark setting
				Text(t("System")).tag(0)
				// TRANSLATORS: Appearance option pinning the app to its light colors
				Text(t("Light")).tag(1)
				// TRANSLATORS: Appearance option pinning the app to its dark colors
				Text(t("Dark")).tag(2)
			}
			.menuPickerTraits()
			// TRANSLATORS: Toggle that renders document text in pure black on white, or white on black
			Toggle(t("High Contrast Text"), isOn: $viewModel.highContrastText)
			// TRANSLATORS: Label for the picker choosing how document text is aligned
			Picker(t("Alignment"), selection: $viewModel.textAlignmentChoice) {
				// TRANSLATORS: Left text alignment option
				Text(t("Left")).tag(0)
				// TRANSLATORS: Center text alignment option
				Text(t("Center")).tag(1)
				// TRANSLATORS: Right text alignment option
				Text(t("Right")).tag(2)
			}
			.menuPickerTraits()
		}
	}
}

struct SettingsView: View {
	@Environment(AppViewModel.self) private var viewModel

	var body: some View {
		Form {
			Section {
				// TRANSLATORS: Toggle to reopen previously open documents on next launch
				Toggle(
					t("Restore last open documents"),
					isOn: Binding(
						get: { viewModel.restorePreviousDocuments },
						set: { viewModel.restorePreviousDocuments = $0 }
					))
				// TRANSLATORS: Toggle controlling whether an upward swipe advances (vs. reverses) navigation
				Toggle(
					t("Swipe up moves forward"),
					isOn: Binding(
						get: { viewModel.swipeUpMovesForward },
						set: { viewModel.swipeUpMovesForward = $0 }
					)
				)
				.accessibilityHint(swipeFooter)
				// TRANSLATORS: Toggle that removes the reading bar's previous/next buttons from the screen reader's swipe order, since the play button's swipe up/down does the same thing
				Toggle(
					t("Hide previous and next buttons"),
					isOn: Binding(
						get: { viewModel.hidePrevNextButtons },
						set: { viewModel.hidePrevNextButtons = $0 }
					))
			} header: {
				// TRANSLATORS: Section header in Settings grouping general app behavior toggles
				Text(t("Behavior"))
			} footer: {
				// The toggle it explains reads it as its hint, so swiping doesn't stop on it as well.
				Text(swipeFooter).accessibilityHidden(true)
			}
			Section {
				// iOS keeps a language for each app on its own page in the Settings app, which is where the system lets one be chosen: an app that changes it itself only sees the change after a relaunch.
				Button {
					if let url = URL(string: UIApplication.openSettingsURLString) {
						UIApplication.shared.open(url)
					}
				} label: {
					// TRANSLATORS: Settings row showing the language Paperback is shown in; choosing it opens Paperback's page in the system Settings app, where the language can be changed
					LabeledContent {
						Text(currentLanguageName).foregroundStyle(.secondary)
					} label: {
						Text(t("Language"))
					}
				}
				.accessibilityHint(languageFooter)
			} footer: {
				Text(languageFooter).accessibilityHidden(true)
			}
			ReadabilitySettingsSection(viewModel: viewModel)
			// TRANSLATORS: Section header in Settings grouping how documents are read in
			Section(t("Documents")) {
				// TRANSLATORS: Label for the picker choosing how the pages of PDF and XPS documents are put in reading order and paragraphs, for every document not given a page layout of its own in the More options menu
				Picker(
					t("Page layout of PDF and XPS documents"),
					selection: Binding(get: { viewModel.pageLayout }, set: { viewModel.pageLayout = $0 })
				) {
					// TRANSLATORS: Page layout choice in Settings: PDF and XPS pages are read in the order the document gives, from its tags where it has them, with wrapped lines joined into paragraphs
					Text(t("Automatic")).tag(PageLayout.automatic)
					// TRANSLATORS: Page layout choice in Settings: the document's own reading order is ignored and the columns of each page are found from where the text sits, then read one after the other. It suits documents whose text is read out of order, such as two-column layouts
					Text(t("By columns, ignoring the document's own order")).tag(PageLayout.columns)
					// TRANSLATORS: Page layout choice in Settings: like reading by columns, but every line is kept apart instead of joined into paragraphs, which suits code, poetry and lists of clauses whose line breaks are the content
					Text(t("By columns, keeping every line apart")).tag(PageLayout.lines)
					// TRANSLATORS: Page layout choice in Settings: PDF and XPS pages are read in the order the document gives, like Automatic, but every line is kept apart instead of joined into paragraphs. No columns are looked for, so a table whose cells wrap over several lines keeps each cell together
					Text(t("In the document's own order, keeping every line apart")).tag(PageLayout.drawnLines)
				}
				.menuPickerTraits()
				// TRANSLATORS: Label for the picker choosing how the math formulas in documents are written in the text
				Picker(
					t("Show math as"),
					selection: Binding(get: { viewModel.mathForm }, set: { viewModel.mathForm = $0 })
				) {
					// TRANSLATORS: Choice for "Show math as": formulas are written in AsciiMath, a plain text notation, such as x^2 + 1/2. AsciiMath is a name; don't translate it
					Text(t("AsciiMath")).tag(MathForm.asciiMath)
					// TRANSLATORS: Choice for "Show math as": formulas are written out in words, such as "x squared plus one half"
					Text(t("Plain words")).tag(MathForm.words)
					// TRANSLATORS: Choice for "Show math as": formulas are written in Nemeth Code, the braille code for math used mainly in the United States, in Unicode braille
					Text(t("Nemeth braille")).tag(MathForm.nemeth)
					// TRANSLATORS: Choice for "Show math as": formulas are written in Unified English Braille, in Unicode braille
					Text(t("Unified English Braille")).tag(MathForm.ueb)
				}
				.menuPickerTraits()
				// TRANSLATORS: Settings switch that leaves the pictures and figures of a document, and their descriptions, out of the text, so reading doesn't stop at them. Scanned pages and comic pages keep theirs, since there the picture is the page. Bookmarks stay where they are either way.
				Toggle(
					t("Hide images and figures"),
					isOn: Binding(get: { viewModel.hideImages }, set: { viewModel.hideImages = $0 }))
				// TRANSLATORS: Settings switch that leaves every blank line out of plain text and RTF documents. With it off, several blank lines in a row are shown as one. Bookmarks stay where they are either way. TXT and RTF are file formats; don't translate them
				Toggle(
					t("Remove blank lines from TXT and RTF documents"),
					isOn: Binding(get: { viewModel.removeBlankLines }, set: { viewModel.removeBlankLines = $0 }))
			}
			TtsSettingsSection(
				ttsManager: viewModel.reading.ttsManager,
				voiceName: voiceName(viewModel.speech.defaultVoice, in: viewModel.reading.ttsManager.availableVoices),
				rate: Binding(get: { viewModel.speech.defaultRate }, set: { viewModel.speech.setDefaultRate($0) }),
				pitch: Binding(get: { viewModel.speech.defaultPitch }, set: { viewModel.speech.setDefaultPitch($0) }),
				stopAfterFindMatch: Binding(
					get: { viewModel.reading.stopAfterFindMatch },
					set: { viewModel.reading.stopAfterFindMatch = $0 }
				),
				onPlaySample: { viewModel.reading.ttsManager.speakSample(speechSampleText) },
				voiceDestination: { voicePicker }
			)
		}
		// TRANSLATORS: Navigation bar title of the Settings screen
		.navigationTitle(t("Settings"))
		.navigationBarTitleDisplayMode(.inline)
	}

	// TRANSLATORS: Footer explaining the "Swipe up moves forward" toggle above it, also VoiceOver's hint on that toggle
	private var swipeFooter: String {
		t("With VoiceOver, swipe up on the play button to move forward, or down to move back.")
	}

	// TRANSLATORS: Footer under the Language row in Settings, explaining where it leads, also VoiceOver's hint on that row
	private var languageFooter: String {
		t("Opens Paperback in the Settings app, where its language can be changed.")
	}

	/// Named in its own language, as the iOS language list names them.
	private var currentLanguageName: String {
		let code = Bundle.main.preferredLocalizations.first ?? "en"
		let locale = Locale(identifier: code)
		return locale.localizedString(forIdentifier: code)?.capitalized(with: locale) ?? code
	}

	private var voicePicker: some View {
		VoicePickerView(ttsManager: viewModel.reading.ttsManager, selected: viewModel.speech.defaultVoice) {
			identifier in
			viewModel.speech.setDefaultVoice(identifier)
		}
	}
}

extension View {
	/// One adjustable element for a screen reader, swiped up or down by `step`, rather than the stepper's separate decrement and increment buttons.
	fileprivate func adjustableStepper(
		label: String, value: String, number: Binding<Int>, in range: ClosedRange<Int>, step: Int
	) -> some View {
		accessibilityElement(children: .ignore)
			.accessibilityLabel(label)
			.accessibilityValue(value)
			.accessibilityAdjustableAction { direction in
				switch direction {
				case .increment: number.wrappedValue = min(number.wrappedValue + step, range.upperBound)
				case .decrement: number.wrappedValue = max(number.wrappedValue - step, range.lowerBound)
				@unknown default: break
				}
			}
	}

	/// A menu picker is already announced as a pop-up button, so without this VoiceOver says "button" twice, as on the More options button.
	fileprivate func menuPickerTraits() -> some View {
		accessibilityRemoveTraits(.isButton)
	}
}

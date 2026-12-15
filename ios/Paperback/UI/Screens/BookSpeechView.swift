import SwiftUI

/// Voice, rate and pitch for the open book, each either its own or the one in Settings.
struct BookSpeechView: View {
	@Environment(AppViewModel.self) private var viewModel

	private var speech: SpeechSettings { viewModel.speech }
	private var ttsManager: TtsManager { viewModel.reading.ttsManager }

	var body: some View {
		Form {
			Section {
				// TRANSLATORS: Switch in Speech for This Book giving the open book a voice of its own instead of the one in Settings
				Toggle(t("Own Voice"), isOn: ownVoice)
					.accessibilityHint(followsSettings)
				if let voice = speech.book.voice {
					NavigationLink {
						VoicePickerView(ttsManager: ttsManager, selected: voice.isEmpty ? nil : voice) { identifier in
							speech.setBookVoice(identifier ?? "")
						}
					} label: {
						HStack {
							Text(t("Voice"))
							Spacer()
							Text(voiceName(voice.isEmpty ? nil : voice, in: ttsManager.availableVoices))
								.foregroundStyle(.secondary)
								.lineLimit(1)
						}
					}
				}
				// TRANSLATORS: Switch in Speech for This Book giving the open book a speech rate of its own instead of the one in Settings
				Toggle(t("Own Rate"), isOn: ownRate)
					.accessibilityHint(followsSettings)
				if let percent = speech.book.ratePercent {
					SpeechRateRow(
						rate: Binding(
							get: { speechRateForPercent(Int(percent)) },
							set: { speech.setBookRatePercent(percentForSpeechRate($0)) }))
				}
				// TRANSLATORS: Switch in Speech for This Book giving the open book a pitch of its own instead of the one in Settings
				Toggle(t("Own Pitch"), isOn: ownPitch)
					.accessibilityHint(followsSettings)
				if let percent = speech.book.pitchPercent {
					SpeechPitchRow(
						pitch: Binding(
							get: { pitchForPercent(Int(percent)) },
							set: { speech.setBookPitchPercent(percentForPitch($0)) }))
				}
			} footer: {
				// Each switch reads it as its hint, so swiping doesn't stop on it as well.
				Text(followsSettings).accessibilityHidden(true)
			}
			Button {
				ttsManager.speakSample(speechSampleText)
			} label: {
				Label(t("Play Sample"), systemImage: "play.circle")
			}
		}
		// TRANSLATORS: Title of the screen, and the document menu item opening it, that gives the open book its own voice, rate and pitch
		.navigationTitle(t("Speech for This Book"))
		.navigationBarTitleDisplayMode(.inline)
	}

	// TRANSLATORS: Footer in Speech for This Book explaining what a switch left off does, also VoiceOver's hint on each switch
	private var ownVoice: Binding<Bool> {
		Binding(
			get: { speech.book.voice != nil },
			set: { speech.setBookVoice($0 ? (speech.effectiveVoice ?? "") : nil) })
	}

	private var ownRate: Binding<Bool> {
		Binding(
			get: { speech.book.ratePercent != nil },
			set: { speech.setBookRatePercent($0 ? percentForSpeechRate(speech.defaultRate) : nil) })
	}

	private var ownPitch: Binding<Bool> {
		Binding(
			get: { speech.book.pitchPercent != nil },
			set: { speech.setBookPitchPercent($0 ? percentForPitch(speech.defaultPitch) : nil) })
	}

	private var followsSettings: String { t("Whatever is switched off follows Settings.") }
}

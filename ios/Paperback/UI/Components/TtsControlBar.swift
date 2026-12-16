import SwiftUI

struct TtsControlBar: View {
	@Environment(AppViewModel.self) private var viewModel

	// Find reads as "Find Previous"/"Find Next" to match the Find screen's own buttons.
	private var prevLabel: String {
		if viewModel.reading.currentNavUnit == .find {
			// TRANSLATORS: Accessibility label for the read-aloud bar's previous button when navigating by Find matches
			return t("Find Previous")
		}
		if case .segment(let type) = viewModel.reading.currentNavUnit {
			return previousUnitLabel(type)
		}
		if viewModel.reading.currentNavUnit == .bookmark {
			// TRANSLATORS: Accessibility label for the read-aloud bar's previous button when navigating by bookmark
			return t("Previous Bookmark")
		}
		// TRANSLATORS: Accessibility label for the "previous" button when navigating audio by time; {} is an amount like "30 seconds"
		return t("Previous {}").replacingOccurrences(of: "{}", with: viewModel.reading.currentNavUnit.name)
	}

	private var nextLabel: String {
		if viewModel.reading.currentNavUnit == .find {
			// TRANSLATORS: Accessibility label for the read-aloud bar's next button when navigating by Find matches
			return t("Find Next")
		}
		if case .segment(let type) = viewModel.reading.currentNavUnit {
			return nextUnitLabel(type)
		}
		if viewModel.reading.currentNavUnit == .bookmark {
			// TRANSLATORS: Accessibility label for the read-aloud bar's next button when navigating by bookmark
			return t("Next Bookmark")
		}
		// TRANSLATORS: Accessibility label for the "next" button when navigating audio by time; {} is an amount like "30 seconds"
		return t("Next {}").replacingOccurrences(of: "{}", with: viewModel.reading.currentNavUnit.name)
	}

	var body: some View {
		@Bindable var ttsManager = viewModel.reading.ttsManager
		HStack(spacing: 0) {
			Menu {
				ForEach(viewModel.reading.availableNavUnits, id: \.self) { unit in
					Button {
						viewModel.reading.changeNavUnit(unit)
					} label: {
						if unit == viewModel.reading.currentNavUnit {
							Label(unit.name, systemImage: "checkmark")
						} else {
							Text(unit.name)
						}
					}
				}
			} label: {
				Text(viewModel.reading.currentNavUnit.name)
					.barChip()
					.frame(width: 84, alignment: .leading)
			}
			// TRANSLATORS: Accessibility label for the control that picks which unit (sentence, paragraph, etc.) prev/next buttons navigate by
			.accessibilityLabel(t("Navigation unit"))
			// TRANSLATORS: VoiceOver accessibility value announcing the currently selected navigation unit for the control above
			.accessibilityValue(viewModel.reading.currentNavUnit.name)
			.accessibilityRemoveTraits(.isButton)
			.accessibilityAdjustableAction { direction in
				let units = viewModel.reading.availableNavUnits
				guard let idx = units.firstIndex(of: viewModel.reading.currentNavUnit) else { return }
				switch direction {
				case .increment:
					viewModel.reading.changeNavUnit(units[(idx + 1) % units.count])
				case .decrement:
					viewModel.reading.changeNavUnit(units[(idx - 1 + units.count) % units.count])
				@unknown default: break
				}
			}
			.padding(.leading, 12)

			Button {
				viewModel.reading.playPrevSegment(speak: viewModel.reading.isPlayingNow)
			} label: {
				Image(systemName: "backward.fill").font(.title2)
			}
			.accessibilityLabel(prevLabel)
			.frame(maxWidth: .infinity, minHeight: 64)
			.contentShape(Rectangle())
			.accessibilityHidden(viewModel.hidePrevNextButtons)

			Button {
				viewModel.reading.togglePlayPause()
			} label: {
				Image(systemName: viewModel.reading.isPlayingNow ? "pause.fill" : "play.fill")
					.font(.title2)
					// White can't be read on the dark appearance's light accent.
					.foregroundStyle(Color("OnAccent"))
					.frame(width: 56, height: 56)
					.background(Circle().fill(.tint))
			}
			.buttonStyle(.plain)
			// TRANSLATORS: Accessibility label for the play/pause button, which toggles between these two states
			.accessibilityLabel(viewModel.reading.isPlayingNow ? t("Pause") : t("Play"))
			.accessibilityAdjustableAction { direction in
				let wasPlaying = viewModel.reading.isPlayingNow
				let forward = viewModel.swipeUpMovesForward
				let tryingNext: Bool
				switch direction {
				case .increment: tryingNext = forward
				case .decrement: tryingNext = !forward
				@unknown default: return
				}
				let moved =
					tryingNext
					? viewModel.reading.playNextSegment(speak: wasPlaying, announce: !wasPlaying)
					: viewModel.reading.playPrevSegment(speak: wasPlaying, announce: !wasPlaying)
				if !moved {
					// TRANSLATORS: Accessibility announcement spoken when trying to navigate past the start or end of the document
					let label = tryingNext ? t("End of document") : t("Beginning of document")
					Task { @MainActor in
						try? await Task.sleep(for: .milliseconds(150))
						UIAccessibility.post(notification: .announcement, argument: label)
					}
				}
			}
			.frame(maxWidth: .infinity, minHeight: 64)
			.contentShape(Rectangle())

			Button {
				viewModel.reading.playNextSegment(speak: viewModel.reading.isPlayingNow)
			} label: {
				Image(systemName: "forward.fill").font(.title2)
			}
			.accessibilityLabel(nextLabel)
			.frame(maxWidth: .infinity, minHeight: 64)
			.contentShape(Rectangle())
			.accessibilityHidden(viewModel.hidePrevNextButtons)

			// Adjustable so a screen reader changes the rate with a swipe rather than a trip into Settings; a recording has a speed of its own instead of the voice's rate.
			Group {
				if viewModel.reading.hasAudio, let narration = viewModel.reading.narration {
					AudioSpeedMenu(narration: narration)
				} else {
					SpeechPercentMenu(
						// TRANSLATORS: VoiceOver accessibility label for the read-aloud bar's speech rate control
						accessibilityLabel: t("Speech Rate"),
						percent: $ttsManager.speechRatePercent,
						presets: speechRatePresets
					) {
						Label("\(ttsManager.speechRatePercent)%", systemImage: "gauge.with.dots.needle.33percent")
							.monospacedDigit()
							.barChip()
							.frame(width: 84, alignment: .trailing)
					}
				}
			}
			.padding(.trailing, 12)
		}
		.padding(.vertical, 6)
	}
}

extension View {
	/// The reading bar's side controls, tinted like buttons so they don't look switched off, and fitting a longer unit name by shrinking it.
	func barChip() -> some View {
		self
			.font(.footnote.weight(.semibold))
			.lineLimit(1)
			.minimumScaleFactor(0.7)
			.foregroundStyle(.tint)
			.padding(.horizontal, 10)
			.padding(.vertical, 7)
			.background(Capsule().fill(.tint.opacity(0.14)))
	}
}

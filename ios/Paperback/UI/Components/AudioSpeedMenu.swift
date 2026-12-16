import SwiftUI

/// The reading bar's speed control on a book with a recording, which changes the recording's speed rather than the voice's.
struct AudioSpeedMenu: View {
	let narration: RecordedNarration

	var body: some View {
		Menu {
			ForEach(audioSpeedPresets, id: \.self) { preset in
				Button {
					narration.setSpeed(preset)
				} label: {
					if preset == narration.speed {
						Label(audioSpeedLabel(preset), systemImage: "checkmark")
					} else {
						Text(audioSpeedLabel(preset))
					}
				}
			}
		} label: {
			Label(audioSpeedLabel(narration.speed), systemImage: "gauge.with.dots.needle.33percent")
				.monospacedDigit()
				.barChip()
				.frame(width: 84, alignment: .trailing)
		}
		// Swiped, like the voice's rate, as a plain adjustable element: a menu is always announced as a pop-up button, and its presets would only be in the way.
		.accessibilityRepresentation {
			// TRANSLATORS: VoiceOver label for the read-aloud bar's control that speeds up or slows down a book's recorded audio
			Text(t("Audio Speed"))
				.accessibilityValue(audioSpeedLabel(narration.speed))
				.accessibilityAdjustableAction { direction in
					switch direction {
					case .increment: narration.setSpeed(narration.speed + audioSpeedStep)
					case .decrement: narration.setSpeed(narration.speed - audioSpeedStep)
					@unknown default: break
					}
				}
		}
	}
}

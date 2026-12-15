import SwiftUI

/// Presets for a tap, and one adjustable value for a screen reader, which a swipe moves by `speechPercentStep`. A screen reader is given a plain adjustable element in the menu's place: a menu is always announced as a pop-up button, and a list of a few numbers popping up was only in the way.
struct SpeechPercentMenu<MenuLabel: View>: View {
	let accessibilityLabel: String
	@Binding var percent: Int
	let presets: [Int]
	@ViewBuilder let label: () -> MenuLabel

	var body: some View {
		Menu {
			ForEach(presets, id: \.self) { preset in
				Button {
					percent = preset
				} label: {
					if preset == percent {
						Label("\(preset)%", systemImage: "checkmark")
					} else {
						Text("\(preset)%")
					}
				}
			}
		} label: {
			label()
		}
		.accessibilityRepresentation {
			Text(accessibilityLabel)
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
}

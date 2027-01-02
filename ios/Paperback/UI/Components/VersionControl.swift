import SwiftUI

/// Which of a book's versions is read, which a VoiceOver swipe steps through and a tap opens the list of. Nothing for a book with only one.
struct VersionControl: View {
	@Environment(AppViewModel.self) private var viewModel

	var body: some View {
		if let version = viewModel.currentVersion {
			Button {
				viewModel.navigation.showVersions = true
			} label: {
				Text(version.label).barChip()
			}
			// TRANSLATORS: VoiceOver label for the Listen screen's control showing, and changing, which version of the book is read, such as which translation in a Bible that holds several
			.accessibilityLabel(t("Version"))
			.accessibilityValue(version.label)
			.accessibilityRemoveTraits(.isButton)
			.accessibilityAdjustableAction { direction in
				switch direction {
				case .increment: viewModel.stepVersion(forward: true)
				case .decrement: viewModel.stepVersion(forward: false)
				@unknown default: break
				}
			}
		}
	}
}

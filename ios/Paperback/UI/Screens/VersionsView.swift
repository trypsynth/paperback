import SwiftUI

struct VersionsView: View {
	@Environment(AppViewModel.self) private var viewModel
	@Environment(\.dismiss) private var dismiss
	@State private var isEditing = false
	/// The version chosen here.
	@State private var chosen: String?

	var body: some View {
		List(viewModel.versions, id: \.path) { version in
			if isEditing {
				Toggle(version.label, isOn: isSteppedTo(version))
					.disabled(viewModel.isOnlyVersionOn(version))
			} else {
				row(version)
			}
		}
		// TRANSLATORS: Navigation title of the screen listing a book's versions, such as the translations in a Bible that holds several
		.navigationTitle(t("Versions"))
		.navigationBarTitleDisplayMode(.inline)
		.toolbar {
			ToolbarItem(placement: .primaryAction) {
				// TRANSLATORS: Button on the Versions screen that turns its list into switches for which versions stepping passes over; Done turns it back
				Button(isEditing ? t("Done") : t("Edit")) { isEditing.toggle() }
			}
		}
		// The screen stays until the version has been read, so VoiceOver doesn't start on the old one.
		.onChange(of: viewModel.activeTab?.version == chosen) { _, isRead in
			if isRead { dismiss() }
		}
	}

	private func row(_ version: Rendition) -> some View {
		let isCurrent = version.path == viewModel.currentVersion?.path
		return Button {
			viewModel.readVersion(version.path)
			chosen = version.path
		} label: {
			HStack {
				Text(version.label)
				Spacer()
				if isCurrent {
					Image(systemName: "checkmark")
						.foregroundStyle(.tint)
						.accessibilityHidden(true)
				}
			}
			.contentShape(Rectangle())
		}
		.buttonStyle(.plain)
		.accessibilityAddTraits(isCurrent ? .isSelected : [])
	}

	private func isSteppedTo(_ version: Rendition) -> Binding<Bool> {
		Binding(
			get: { !viewModel.passedOverVersions.contains(version.path) },
			set: { viewModel.setVersion(version.path, passedOver: !$0) })
	}
}

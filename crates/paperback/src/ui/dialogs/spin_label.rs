use objc2::{ClassType, rc::Retained, runtime::NSObjectProtocol};
use objc2_app_kit::{NSAccessibility, NSTextField, NSView};
use wxdragon::prelude::*;

/// Links a spin control's text field to its label, so VoiceOver reads the label as the field's name.
///
/// wxWidgets links the label to the spin control's own view, but VoiceOver skips that view and reads the text field and
/// the stepper inside it, so the field had no name.
pub(super) fn link_label(spin: SpinCtrl, label: StaticText) {
	let (spin_view, label_view) = (spin.get_handle().cast::<NSView>(), label.get_handle().cast::<NSView>());
	if spin_view.is_null() || label_view.is_null() {
		return;
	}
	// wxWidgets owns both live views and we are on the UI thread.
	let (spin_view, label_view) = unsafe { (&*spin_view, &*label_view) };
	if let Some(field) = text_field(spin_view) {
		// The label is a static text view, the type VoiceOver expects of a title element, and wxWidgets keeps it alive
		// as long as the field.
		unsafe { field.setAccessibilityTitleUIElement(Some(label_view)) };
	}
}

fn text_field(view: &NSView) -> Option<Retained<NSView>> {
	view.subviews()
		.iter()
		.find_map(|child| if child.isKindOfClass(NSTextField::class()) { Some(child) } else { text_field(&child) })
}

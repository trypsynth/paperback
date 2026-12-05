use objc2::{ClassType, rc::Retained, runtime::NSObjectProtocol};
use objc2_app_kit::{NSAccessibility, NSTextField, NSView};
use objc2_foundation::NSString;
use wxdragon::prelude::*;

/// Names a spin control's text field after its label, so VoiceOver says what the field is for.
///
/// wxWidgets names the spin control's own view, but VoiceOver skips that view and reads the text field and the stepper
/// inside it, so the field had no name. Linking the field to its label isn't enough: VoiceOver doesn't read a text
/// field's title element.
pub(super) fn link_label(spin: SpinCtrl, label: &str) {
	let spin_view = spin.get_handle().cast::<NSView>();
	if spin_view.is_null() {
		return;
	}
	// wxWidgets owns the live view and we are on the UI thread.
	if let Some(field) = text_field(unsafe { &*spin_view }) {
		let name = label.replace('&', "");
		field.setAccessibilityLabel(Some(&NSString::from_str(name.trim_end_matches(':').trim())));
	}
}

fn text_field(view: &NSView) -> Option<Retained<NSView>> {
	view.subviews()
		.iter()
		.find_map(|child| if child.isKindOfClass(NSTextField::class()) { Some(child) } else { text_field(&child) })
}

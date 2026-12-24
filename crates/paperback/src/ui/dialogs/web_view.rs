use std::{cell::Cell, rc::Rc};

use paperback_core::parser::is_external_url;
use patois::t;
use wxdragon::{
	event::WebViewEvents,
	prelude::*,
	utils::{BrowserLaunchFlags, launch_default_browser},
	widgets::WebView,
};

thread_local! {
	pub static ACTIVE_WEB_VIEW: Cell<Option<Dialog>> = const { Cell::new(None) };
}

pub fn show_web_view_dialog(parent: &Frame, title: &str, url_or_content: &str, is_url: bool) {
	let dialog = Dialog::builder(parent, title)
		.with_style(DialogStyle::DefaultDialogStyle | DialogStyle::ResizeBorder)
		.with_size(parent.from_dip_int(800), parent.from_dip_int(600))
		.build();
	let _destroy = super::DestroyOnDrop(dialog);
	ACTIVE_WEB_VIEW.with(|v| v.set(Some(dialog)));
	let web_view = WebView::builder(&dialog).build();
	web_view.add_script_message_handler("wx");
	// EndModal asserts on a dialog that is no longer modal, so only the first close acts; one Escape can post several close messages if fragment-link loads stacked listeners.
	let closing = Rc::new(Cell::new(false));
	let dialog_for_close = dialog;
	let closing_for_script = Rc::clone(&closing);
	web_view.on_script_message_received(move |event| {
		if event.get_string() == Some("close_dialog".to_string()) && !closing_for_script.replace(true) {
			dialog_for_close.end_modal(ID_CANCEL);
		}
	});
	// Web links open in the default browser, never in this window. The URL is on `get_url`: wx leaves the event's string empty for navigation.
	web_view.on_navigating(|event| {
		if let Some(url) = event.get_url().filter(|url| is_external_url(url)) {
			event.event.event.veto();
			launch_default_browser(&url, BrowserLaunchFlags::Default);
		}
	});
	// A link that asks for a new window (`target="_blank"`) skips navigating.
	web_view.on_new_window(|event| {
		if let Some(url) = event.get_url().filter(|url| is_external_url(url)) {
			launch_default_browser(&url, BrowserLaunchFlags::Default);
		}
	});
	if is_url {
		web_view.load_url(url_or_content);
	} else {
		let full_html = if url_or_content.to_lowercase().contains("<html") {
			url_or_content.to_string()
		} else {
			format!("<html><head><title>{title}</title></head><body>{url_or_content}</body></html>")
		};
		web_view.set_page(&full_html, "");
	}
	let web_view_for_load = web_view;
	web_view.on_loaded(move |_| {
		// A fragment-link load keeps the document, so the flag stops a second listener; a real load clears it.
		web_view_for_load.run_script(
			"if (!window.__paperbackEscapeHooked) { \
             window.__paperbackEscapeHooked = true; \
             document.addEventListener('keydown', function(event) { \
             if (event.key === 'Escape' || event.keyCode === 27) { \
             window.wx.postMessage('close_dialog'); \
             } \
             }); \
             }",
		);
	});
	// TRANSLATORS: Label for a button that closes the Web View dialog
	let close_button = Button::builder(&dialog).with_id(ID_CANCEL).with_label(&t("Close")).build();
	let dialog_for_ok = dialog;
	let closing_for_button = Rc::clone(&closing);
	close_button.on_click(move |_| {
		if !closing_for_button.replace(true) {
			dialog_for_ok.end_modal(ID_OK);
		}
	});
	dialog.set_escape_id(ID_CANCEL);
	let sizer = BoxSizer::builder(Orientation::Vertical).build();
	sizer.add(&web_view, 1, SizerFlag::Expand | SizerFlag::All, 5);
	let button_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	button_sizer.add_stretch_spacer(1);
	button_sizer.add(&close_button, 0, SizerFlag::All, 5);
	sizer.add_sizer(&button_sizer, 0, SizerFlag::Expand, 0);
	// Not `hide_close_button`: Escape inside the page closes through the script above, and a second close would assert.
	#[cfg(target_os = "macos")]
	close_button.show(false);
	dialog.set_sizer(sizer, true);
	dialog.centre();
	dialog.show_modal();
	ACTIVE_WEB_VIEW.with(|v| v.set(None));
}

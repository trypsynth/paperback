pub(super) use wx_utils::{
	add_ok_cancel_footer, add_single_button_footer, bind_enter_confirms, build_ok_cancel_buttons, dialog_padding,
};
use wxdragon::prelude::{Dialog, SpinCtrl, StaticText, WxWidget};

#[cfg(target_os = "macos")]
mod activation;
#[cfg(target_os = "macos")]
use activation::{bind_enter, bind_enter_button, bind_escape_closes};
#[cfg(target_os = "macos")]
use wxdragon::prelude::Button;
#[cfg(target_os = "macos")]
mod read_only_tree;
#[cfg(target_os = "macos")]
use read_only_tree::make_read_only;
#[cfg(target_os = "macos")]
mod spin_label;

/// wxDragon's `Dialog` is `Copy` with no `Drop`, so one never destroyed stayed alive, hidden, with all its controls and handlers until exit.
struct DestroyOnDrop(Dialog);

impl Drop for DestroyOnDrop {
	fn drop(&mut self) {
		self.0.destroy();
	}
}

/// macOS dialogs close with Escape and the window's close button, so a lone Close button is clutter there. Hidden, it takes no room in its sizer.
#[cfg(target_os = "macos")]
fn hide_close_button(dialog: Dialog, button: Button) {
	button.show(false);
	bind_escape_closes(dialog);
}

/// NVDA counts the focused item's siblings with one cross-process message each on every tree move, so more than this under one parent are split into groups to keep arrow keys from lagging.
#[cfg(target_os = "windows")]
const MAX_TREE_SIBLINGS: usize = 500;

#[cfg(target_os = "windows")]
fn tree_group_label(first: &str, last: &str) -> String {
	// TRANSLATORS: A group of entries in the table of contents or the headings tree, when a book has too many to list under one heading. The first {} is the first entry in the group, the second the last.
	patois::t("{} to {}").replacen("{}", first, 1).replacen("{}", last, 1)
}

mod about;
pub use about::show_about_dialog;
mod batch_ocr;
pub use batch_ocr::show_batch_ocr_dialog;
mod all_documents;
pub use all_documents::show_all_documents_dialog;
mod bookmark;
pub use bookmark::{show_bookmark_dialog, text_snippets};
mod document_info;
mod export_annotations;
mod export_braille;
mod export_ebraille;
pub use document_info::show_document_info_dialog;
pub use export_annotations::show_export_annotations_dialog;
pub use export_braille::{confirm_wrong_table, show_export_braille_dialog};
pub use export_ebraille::show_export_ebraille_dialog;
mod elements;
pub use elements::{ElementsData, ElementsKind, show_elements_dialog};
mod go_to;
mod go_to_line;
pub use go_to_line::show_go_to_line_dialog;
mod go_to_page;
pub use go_to_page::show_go_to_page_dialog;
mod go_to_percent;
pub use go_to_percent::show_go_to_percent_dialog;
mod go_to_time;
pub use go_to_time::show_go_to_time_dialog;
mod image_text;
pub use image_text::show_image_text_dialog;
#[cfg(target_os = "linux")]
mod linux_setup;
#[cfg(target_os = "linux")]
pub use linux_setup::{ChoiceAction, SetupChoice, show_linux_setup_dialog};
mod note_entry;
pub use note_entry::show_note_entry_dialog;
mod open_as;
pub use open_as::show_open_as_dialog;
mod open_url;
pub mod scan;
pub use open_url::{confirm_download, show_open_url_dialog};
mod options;
pub(crate) use options::AUDIO_SEEK_AMOUNTS_SECONDS;
#[cfg(target_os = "linux")]
pub use options::is_settings_open;
#[cfg(target_os = "macos")]
pub use options::{LiveContext, SettingsWindow};
#[cfg(not(target_os = "macos"))]
pub use options::{OptionsContext, show_options_dialog};
pub use options::{OptionsDialogResult, PlaySample};
#[cfg(any(target_os = "windows", target_os = "macos"))]
mod scribe_documents;
#[cfg(any(target_os = "windows", target_os = "macos"))]
pub use scribe_documents::{Chosen, show_scribe_documents};
mod shortcuts;
pub use shortcuts::{Keymap, prompt_for_shortcuts};
mod sleep_timer;
pub use sleep_timer::show_sleep_timer_dialog;
mod toc;
pub use toc::show_toc_dialog;
mod view_note;
pub use view_note::show_view_note_dialog;
mod versions;
pub use versions::show_versions_dialog;
mod web_view;
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub use web_view::ACTIVE_WEB_VIEW;
pub use web_view::show_web_view_dialog;
mod word_count;
pub use word_count::{AudioOnlySummary, show_word_count_dialog};
mod zip_entries;
pub use zip_entries::{ZipChoice, show_zip_entries_dialog};

/// Names a spin control after the label before it, for screen readers that don't make the link themselves.
#[cfg_attr(not(target_os = "macos"), expect(unused_variables, reason = "only macOS needs the link"))]
fn link_spin_label(spin: SpinCtrl, label: StaticText) {
	#[cfg(target_os = "macos")]
	spin_label::link_label(spin, &label.get_label());
}

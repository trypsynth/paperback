mod app;
mod audio;
mod availability;
mod background;
mod bookmark_sounds;
mod bookmarks;
mod commands;
mod dialogs;
mod document_manager;
#[cfg(target_os = "windows")]
mod external_caret;
mod find;
mod help;
mod icon;
#[cfg(target_os = "macos")]
mod link_cache_macos;
#[cfg(target_os = "windows")]
mod link_format;
#[cfg(target_os = "macos")]
mod link_format_macos;
#[cfg(target_os = "macos")]
mod mac_shortcuts;
mod main_window;
mod menu;
mod menu_ids;
mod navigation;
mod once;
#[cfg(target_os = "windows")]
mod paragraph_format;
mod pictures;
#[cfg(target_os = "macos")]
mod pictures_macos;
#[cfg(target_os = "windows")]
mod pictures_windows;
mod readability;
#[cfg(target_os = "linux")]
mod readability_linux;
#[cfg(target_os = "macos")]
mod readability_macos;
mod reader_ctrl;
mod reader_input;
#[cfg(target_os = "windows")]
mod reader_units;
#[cfg(target_os = "windows")]
mod rtf_stream;
mod scan_row;
mod scan_session;
#[cfg(any(target_os = "windows", target_os = "macos"))]
mod scribe_conversion;
#[cfg(any(target_os = "windows", target_os = "macos"))]
mod scribe_saving;
mod selection;
mod sleep_timer;
mod sounds;
mod status;
mod text_render;
#[cfg(target_os = "windows")]
mod tray;
mod window_geometry;

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub use app::keep_door;
#[cfg(target_os = "windows")]
pub(crate) use app::main_window_from_ptr;
pub use app::{PaperbackApp, note_update_refused, quit_for_update};
#[cfg(target_os = "linux")]
pub use dialogs::{ChoiceAction, SetupChoice, show_linux_setup_dialog};
pub use main_window::MainWindow;

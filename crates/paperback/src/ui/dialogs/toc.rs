use std::{cell::Cell, rc::Rc};
#[cfg(not(target_os = "windows"))]
use std::{collections::HashMap, ffi::c_void};

use paperback_core::document::TocItem;
use patois::t;
#[cfg(not(target_os = "windows"))]
use wxdragon::id::ID_OK;
use wxdragon::prelude::*;

#[cfg(target_os = "windows")]
const KEY_SPACE: i32 = 32;

pub fn show_toc_dialog(parent: &Frame, toc_items: &[TocItem], current_offset: i32) -> Option<i32> {
	#[cfg(not(target_os = "windows"))]
	return show_toc_dialog_dv(parent, toc_items, current_offset);
	#[cfg(target_os = "windows")]
	return show_toc_dialog_wx(parent, toc_items, current_offset);
}

#[cfg(not(target_os = "windows"))]
fn show_toc_dialog_dv(parent: &Frame, toc_items: &[TocItem], current_offset: i32) -> Option<i32> {
	// TRANSLATORS: Title of the Table of Contents dialog
	let dialog_title = t("Table of Contents");
	let dialog = Dialog::builder(parent, &dialog_title).build();
	let _destroy = super::DestroyOnDrop(dialog);
	let selected_offset = Rc::new(Cell::new(-1i32));
	#[cfg(target_os = "macos")]
	// Without a second element in the window, VoiceOver opens inside a cell rather than on the table, and then loses track of the arrow keys. Created before the tree, which takes its name from it.
	let label = StaticText::builder(&dialog).with_label(&dialog_title).build();
	let tree = DataViewTreeCtrl::builder(&dialog).with_size(dialog.from_dip(Size::new(400, 500))).build();
	#[cfg(target_os = "macos")]
	super::make_read_only(tree);
	let mut item_offsets: HashMap<usize, i32> = HashMap::new();
	populate_toc_tree_dv(tree, &DataViewItem::default(), toc_items, &mut item_offsets);
	if current_offset != -1 {
		find_and_select_dv(tree, &DataViewItem::default(), current_offset, &item_offsets);
	}
	let item_offsets = Rc::new(item_offsets);
	bind_toc_selection_dv(tree, Rc::clone(&item_offsets), Rc::clone(&selected_offset));
	bind_toc_activation_dv(dialog, tree, Rc::clone(&item_offsets), Rc::clone(&selected_offset));
	// The preselected entry is set before the selection listener is attached, so Go or Return reads the live selection rather than a cached offset.
	let resolve_selected: Rc<dyn Fn() -> Option<i32>> = {
		let tree_for_ok = tree;
		let offsets_for_ok = Rc::clone(&item_offsets);
		Rc::new(move || {
			let item = tree_for_ok.get_selection()?;
			let id_ptr = item.get_id::<c_void>()?;
			offsets_for_ok.get(&(id_ptr as usize)).copied()
		})
	};
	// On macOS, Return goes to the selected entry and Escape or the close button cancels, so the dialog has no buttons.
	#[cfg(target_os = "macos")]
	{
		let selected_for_enter = Rc::clone(&selected_offset);
		super::bind_enter(dialog, move || {
			let Some(offset) = resolve_selected() else { return false };
			selected_for_enter.set(offset);
			dialog.end_modal(ID_OK);
			true
		});
		super::bind_escape_closes(dialog);
		bind_toc_layout_dv(dialog, tree, Some(label), None);
	}
	#[cfg(not(target_os = "macos"))]
	{
		let (ok_button, cancel_button) = build_toc_buttons(dialog);
		bind_toc_ok(dialog, ok_button, Rc::clone(&selected_offset), resolve_selected);
		bind_toc_layout_dv(dialog, tree, None, Some((ok_button, cancel_button)));
	}
	tree.set_focus();
	if dialog.show_modal() == ID_OK {
		let offset = selected_offset.get();
		if offset >= 0 { Some(offset) } else { None }
	} else {
		None
	}
}

#[cfg(not(target_os = "windows"))]
fn populate_toc_tree_dv(
	tree: DataViewTreeCtrl,
	parent: &DataViewItem,
	items: &[TocItem],
	item_offsets: &mut HashMap<usize, i32>,
) {
	for item in items {
		// TRANSLATORS: Placeholder text shown in the table of contents tree when an entry has no title
		let display_text = if item.name.is_empty() { t("Untitled") } else { item.name.clone() };
		let offset = i32::try_from(item.offset.get()).unwrap_or(i32::MAX);
		let node = if item.children.is_empty() {
			tree.append_item(parent, &display_text, -1)
		} else {
			tree.append_container(parent, &display_text, -1, -1)
		};
		if let Some(id_ptr) = node.get_id::<c_void>() {
			item_offsets.insert(id_ptr as usize, offset);
		}
		if !item.children.is_empty() {
			populate_toc_tree_dv(tree, &node, &item.children, item_offsets);
		}
	}
}

#[cfg(not(target_os = "windows"))]
fn bind_toc_selection_dv(
	tree: DataViewTreeCtrl,
	item_offsets: Rc<HashMap<usize, i32>>,
	selected_offset: Rc<Cell<i32>>,
) {
	tree.on_selection_changed(move |event| {
		if let Some(item) = event.get_item()
			&& let Some(id_ptr) = item.get_id::<c_void>()
			&& let Some(&offset) = item_offsets.get(&(id_ptr as usize))
		{
			selected_offset.set(offset);
		}
	});
}

#[cfg(not(target_os = "windows"))]
fn bind_toc_activation_dv(
	dialog: Dialog,
	tree: DataViewTreeCtrl,
	item_offsets: Rc<HashMap<usize, i32>>,
	selected_offset: Rc<Cell<i32>>,
) {
	let dialog_for_activate = dialog;
	tree.on_item_activated(move |event| {
		if let Some(item) = event.get_item()
			&& let Some(id_ptr) = item.get_id::<c_void>()
			&& let Some(&offset) = item_offsets.get(&(id_ptr as usize))
		{
			event.event.skip(false);
			selected_offset.set(offset);
			dialog_for_activate.end_modal(ID_OK);
		}
	});
}

#[cfg(not(target_os = "windows"))]
fn bind_toc_layout_dv(
	dialog: Dialog,
	tree: DataViewTreeCtrl,
	label: Option<StaticText>,
	buttons: Option<(Button, Button)>,
) {
	let padding = super::dialog_padding(&dialog);
	let content_sizer = BoxSizer::builder(Orientation::Vertical).build();
	if let Some(label) = label {
		content_sizer.add(&label, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, padding);
	}
	content_sizer.add(&tree, 1, SizerFlag::Expand | SizerFlag::All, padding);
	if let Some((ok_button, cancel_button)) = buttons {
		let button_sizer = BoxSizer::builder(Orientation::Horizontal).build();
		button_sizer.add_stretch_spacer(1);
		button_sizer.add(&ok_button, 0, SizerFlag::Right, padding);
		button_sizer.add(&cancel_button, 0, SizerFlag::Right, padding);
		content_sizer.add_sizer(&button_sizer, 0, SizerFlag::Expand | SizerFlag::Bottom | SizerFlag::Right, padding);
	}
	dialog.set_sizer_and_fit(content_sizer, true);
	dialog.centre();
}

#[cfg(not(target_os = "windows"))]
fn find_and_select_dv(
	tree: DataViewTreeCtrl,
	parent: &DataViewItem,
	offset: i32,
	item_offsets: &HashMap<usize, i32>,
) -> bool {
	let count = tree.get_child_count(parent);
	for i in 0..count {
		let child = tree.get_nth_child(parent, i);
		if let Some(id_ptr) = child.get_id::<c_void>()
			&& item_offsets.get(&(id_ptr as usize)) == Some(&offset)
		{
			tree.select(&child);
			tree.ensure_visible(&child);
			return true;
		}
		if find_and_select_dv(tree, &child, offset, item_offsets) {
			return true;
		}
	}
	false
}

#[cfg(target_os = "windows")]
fn show_toc_dialog_wx(parent: &Frame, toc_items: &[TocItem], current_offset: i32) -> Option<i32> {
	// TRANSLATORS: Title of the Table of Contents dialog
	let dialog_title = t("Table of Contents");
	let dialog = Dialog::builder(parent, &dialog_title).build();
	let _destroy = super::DestroyOnDrop(dialog);
	let selected_offset = Rc::new(Cell::new(-1));
	let (tree, _root) = build_toc_tree(dialog, toc_items, current_offset);
	bind_toc_selection(tree, Rc::clone(&selected_offset));
	bind_toc_activation(dialog, tree, Rc::clone(&selected_offset));
	bind_toc_search(tree);
	let (ok_button, cancel_button) = build_toc_buttons(dialog);
	// The preselected entry is set before the selection listener is attached, so OK reads the live selection rather than a cached offset.
	let resolve_selected: Rc<dyn Fn() -> Option<i32>> = {
		let tree_for_ok = tree;
		Rc::new(move || {
			let item = tree_for_ok.get_selection()?;
			let data = tree_for_ok.get_custom_data_direct(&item)?;
			data.downcast_ref::<i32>().copied()
		})
	};
	bind_toc_ok(dialog, ok_button, Rc::clone(&selected_offset), resolve_selected);
	bind_toc_layout(dialog, tree, ok_button, cancel_button);
	tree.set_focus();
	if dialog.show_modal() == ID_OK {
		let offset = selected_offset.get();
		if offset >= 0 { Some(offset) } else { None }
	} else {
		None
	}
}

#[cfg(target_os = "windows")]
fn build_toc_tree(dialog: Dialog, toc_items: &[TocItem], current_offset: i32) -> (TreeCtrl, TreeItemId) {
	let tree = TreeCtrl::builder(&dialog)
		.with_style(TreeCtrlStyle::Default | TreeCtrlStyle::HideRoot)
		.with_size(dialog.from_dip(Size::new(400, 500)))
		.build();
	let root = tree.add_root("Root", None, None).unwrap();
	populate_toc_tree(tree, &root, toc_items);
	if current_offset != -1 {
		find_and_select_item(tree, &root, current_offset);
	}
	(tree, root)
}

#[cfg(target_os = "windows")]
fn bind_toc_selection(tree: TreeCtrl, selected_offset: Rc<Cell<i32>>) {
	let tree_for_sel = tree;
	tree.on_selection_changed(move |event| {
		if let Some(item) = event.get_item()
			&& let Some(data) = tree_for_sel.get_custom_data_direct(&item)
			&& let Some(offset) = data.downcast_ref::<i32>()
		{
			selected_offset.set(*offset);
		}
	});
}

#[cfg(target_os = "windows")]
fn bind_toc_activation(dialog: Dialog, tree: TreeCtrl, selected_offset: Rc<Cell<i32>>) {
	let dialog_for_activate = dialog;
	let tree_for_activate = tree;
	tree.on_item_activated(move |event| {
		if let Some(item) = event.get_item()
			&& let Some(data) = tree_for_activate.get_custom_data_direct(&item)
			&& let Some(offset) = data.downcast_ref::<i32>()
		{
			selected_offset.set(*offset);
			dialog_for_activate.end_modal(ID_OK);
		}
	});
}

#[cfg(target_os = "windows")]
fn bind_toc_search(tree: TreeCtrl) {
	// Space would fire `item_activated`, which the dialog treats as OK.
	tree.bind_internal(EventType::KEY_DOWN, move |event| {
		if let Some(key) = event.get_key_code()
			&& key == KEY_SPACE
		{
			event.skip(false);
			return;
		}
		event.skip(true);
	});
}

#[cfg(target_os = "windows")]
fn bind_toc_layout(dialog: Dialog, tree: TreeCtrl, ok_button: Button, cancel_button: Button) {
	let padding = super::dialog_padding(&dialog);
	let content_sizer = BoxSizer::builder(Orientation::Vertical).build();
	content_sizer.add(&tree, 1, SizerFlag::Expand | SizerFlag::All, padding);
	let button_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	button_sizer.add_stretch_spacer(1);
	button_sizer.add(&ok_button, 0, SizerFlag::Right, padding);
	button_sizer.add(&cancel_button, 0, SizerFlag::Right, padding);
	content_sizer.add_sizer(&button_sizer, 0, SizerFlag::Expand | SizerFlag::Bottom | SizerFlag::Right, padding);
	dialog.set_sizer_and_fit(content_sizer, true);
	dialog.centre();
}

#[cfg(target_os = "windows")]
fn populate_toc_tree(tree: TreeCtrl, parent: &TreeItemId, items: &[TocItem]) {
	if items.len() > super::MAX_TREE_SIBLINGS {
		for group in items.chunks(super::MAX_TREE_SIBLINGS) {
			let label = super::tree_group_label(&toc_label(&group[0]), &toc_label(&group[group.len() - 1]));
			if let Some(id) = tree.append_item(parent, &label, None, None) {
				append_toc_items(tree, &id, group);
			}
		}
	} else {
		append_toc_items(tree, parent, items);
	}
}

#[cfg(target_os = "windows")]
fn append_toc_items(tree: TreeCtrl, parent: &TreeItemId, items: &[TocItem]) {
	for item in items {
		let offset = i32::try_from(item.offset.get()).unwrap_or(i32::MAX);
		if let Some(id) = tree.append_item_with_data(parent, &toc_label(item), offset, None, None)
			&& !item.children.is_empty()
		{
			populate_toc_tree(tree, &id, &item.children);
		}
	}
}

#[cfg(target_os = "windows")]
fn toc_label(item: &TocItem) -> String {
	// TRANSLATORS: Placeholder text shown in the table of contents tree when an entry has no title
	if item.name.is_empty() { t("Untitled") } else { item.name.clone() }
}

#[cfg(target_os = "windows")]
fn find_and_select_item(tree: TreeCtrl, parent: &TreeItemId, offset: i32) -> bool {
	if let Some((child, mut cookie)) = tree.get_first_child(parent) {
		let mut current_child = Some(child);
		while let Some(item) = current_child {
			if let Some(data) = tree.get_custom_data_direct(&item)
				&& let Some(item_offset) = data.downcast_ref::<i32>()
				&& *item_offset == offset
			{
				tree.select_item(&item);
				tree.set_focused_item(&item);
				tree.ensure_visible(&item);
				return true;
			}
			if find_and_select_item(tree, &item, offset) {
				return true;
			}
			current_child = tree.get_next_child(parent, &mut cookie);
		}
	}
	false
}

#[cfg(not(target_os = "macos"))]
fn build_toc_buttons(dialog: Dialog) -> (Button, Button) {
	// Not `ID_OK`, so the custom handler can keep the dialog open until something is selected.
	// TRANSLATORS: Button that goes to the selected entry in the Elements or Table of Contents dialog
	let ok_button = Button::builder(&dialog).with_label(&t("Go")).build();
	// TRANSLATORS: Label for the cancellation button
	let cancel_button = Button::builder(&dialog).with_id(ID_CANCEL).with_label(&t("Cancel")).build();
	(ok_button, cancel_button)
}

#[cfg(not(target_os = "macos"))]
fn bind_toc_ok(
	dialog: Dialog,
	ok_button: Button,
	selected_offset: Rc<Cell<i32>>,
	resolve_selected: Rc<dyn Fn() -> Option<i32>>,
) {
	dialog.set_escape_id(ID_CANCEL);
	let dialog_for_ok = dialog;
	ok_button.on_click(move |_| {
		if let Some(offset) = resolve_selected() {
			selected_offset.set(offset);
			dialog_for_ok.end_modal(ID_OK);
		} else {
			wx_utils::show_info(
				&dialog_for_ok,
				// TRANSLATORS: Error message shown when the user attempts to confirm the Table of Contents dialog without having selected any section
				t("Please select a section from the table of contents."),
				// TRANSLATORS: Title of the error dialog shown when the user attempts to confirm the Table of Contents dialog without having selected any section
				&t("No Selection"),
			);
		}
	});
}

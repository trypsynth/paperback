use scraper::{ElementRef, Html, Node};

use crate::{
	document::DocLen,
	parser::convert::formula::{formula_text, is_dom_formula},
	util::{
		html::push_escaped,
		text::{collapse_whitespace, trim_string},
	},
};

/// Only the outermost table's grid is honoured; a nested `<table>` is flattened into its enclosing cell's text.
#[must_use]
pub fn html_table_to_tsv(html: &str) -> String {
	let fragment = Html::parse_fragment(html);
	let Some(table) = find_first_table(fragment.tree.root()) else {
		return String::new();
	};
	let mut rows: Vec<String> = Vec::new();
	collect_rows(table, &mut rows);
	rows.join("\n")
}

#[must_use]
pub fn html_table_to_display(html: &str, inline: bool) -> String {
	tsv_to_display(&html_table_to_tsv(html), inline)
}

/// Cells are plain text; the `html_table_to_*` functions collapse their whitespace downstream.
#[must_use]
pub fn build_html_table_from_grid(rows: &[Vec<String>]) -> String {
	let mut html = String::from("<table border=\"1\">");
	for row in rows {
		html.push_str("<tr>");
		for cell in row {
			html.push_str("<td>");
			for ch in cell.chars() {
				push_escaped(ch, &mut html);
			}
			html.push_str("</td>");
		}
		html.push_str("</tr>");
	}
	html.push_str("</table>");
	html
}

fn tsv_to_display(tsv: &str, inline: bool) -> String {
	if inline {
		return tsv.to_string();
	}
	let first_line = tsv.split('\n').next().unwrap_or("");
	if first_line.is_empty() { "[Table]".to_string() } else { format!("[Table]: {}", first_line.replace('\t', " ")) }
}

#[must_use]
pub fn table_caption_from_html(html: &str) -> Option<String> {
	let fragment = Html::parse_fragment(html);
	let table = find_first_table(fragment.tree.root())?;
	if let Some(caption) = caption_element_text(table) {
		return Some(caption);
	}
	// Reuse the already-parsed tree instead of calling html_table_to_tsv(html) again.
	let mut rows: Vec<String> = Vec::new();
	collect_rows(table, &mut rows);
	let first_row = first_tsv_row_text(&rows.join("\n"));
	if first_row.is_empty() { None } else { Some(first_row) }
}

fn caption_element_text(table: ego_tree::NodeRef<'_, Node>) -> Option<String> {
	for child in table.children() {
		if let Node::Element(element) = child.value()
			&& element.name() == "caption"
		{
			let caption = cell_text(child);
			if !caption.is_empty() {
				return Some(caption);
			}
		}
	}
	None
}

#[must_use]
pub fn table_caption_from_tsv(tsv: &str) -> String {
	let caption = first_tsv_row_text(tsv);
	if caption.is_empty() { "table".to_string() } else { caption }
}

fn first_tsv_row_text(tsv: &str) -> String {
	let first_line = tsv.split('\n').next().unwrap_or("").replace('\t', " ");
	trim_string(&collapse_whitespace(&first_line))
}

pub struct TableRenderBundle {
	pub caption: String,
	pub lines: Vec<String>,
	pub length: DocLen,
	/// The formulas the table's text shows, so each can be navigated to there: every one in an inline table, and those in the summary line of a table shown as a link.
	pub formulas: Vec<TableFormula>,
	/// Every id inside the table, from the start of its text: at the cell it is in when the rows are the text, and at the table when a summary line stands for them. A link into a row of a reference table, as Qt's documentation has throughout, then lands on that row.
	pub ids: Vec<(String, DocLen)>,
}

/// A formula shown in a table's text.
pub struct TableFormula {
	/// From the start of the table's text.
	pub offset: DocLen,
	pub text: String,
	pub mathml: String,
	/// The ids inside it, which should lead to the formula rather than to the table.
	pub ids: Vec<String>,
}

#[must_use]
pub fn display_lines_and_length(display_text: &str) -> (Vec<String>, DocLen) {
	if display_text.is_empty() {
		return (Vec::new(), DocLen::ZERO);
	}
	let lines: Vec<String> = display_text.split('\n').map(str::to_string).collect();
	let length = lines.iter().map(|line| DocLen::of(line) + DocLen::ONE).sum();
	(lines, length)
}

#[must_use]
pub fn table_render_bundle(html: &str, inline: bool) -> TableRenderBundle {
	let fragment = Html::parse_fragment(html);
	let table = find_first_table(fragment.tree.root());
	let (tsv, caption) = table.map_or_else(
		|| (String::new(), table_caption_from_tsv("")),
		|table| {
			let mut rows: Vec<String> = Vec::new();
			collect_rows(table, &mut rows);
			let tsv = rows.join("\n");
			let caption = caption_element_text(table).unwrap_or_else(|| table_caption_from_tsv(&tsv));
			(tsv, caption)
		},
	);
	let display = tsv_to_display(&tsv, inline);
	let formulas = table.map(|table| place_formulas(table, &display)).unwrap_or_default();
	let ids = table.map(|table| place_ids(table, inline)).unwrap_or_default();
	let (lines, length) = display_lines_and_length(&display);
	TableRenderBundle { caption, lines, length, formulas, ids }
}

fn ids_within(node: ego_tree::NodeRef<'_, Node>) -> impl Iterator<Item = String> + '_ {
	node.descendants().filter_map(|descendant| match descendant.value() {
		Node::Element(element) => element.attr("id").or_else(|| element.attr("name")).map(str::to_string),
		_ => None,
	})
}

/// Walks the rows and cells as `collect_rows` and `collect_cells` make the text, so each cell's place is the text before it: the rows before, and the cells before in its row with a tab after each. An id outside every cell, such as a caption's, is at the table; one in a cell's nested table is at that cell, where its text is.
fn place_ids(table: ego_tree::NodeRef<'_, Node>, inline: bool) -> Vec<(String, DocLen)> {
	let mut placed: Vec<(String, DocLen)> = ids_within(table).map(|id| (id, DocLen::ZERO)).collect();
	if !inline {
		return placed;
	}
	let mut rows = Vec::new();
	collect_row_nodes(table, false, &mut rows);
	let mut row_start = DocLen::ZERO;
	for (row, _) in rows {
		placed.extend(ids_within(row).map(|id| (id, row_start)));
		let mut cells = Vec::new();
		collect_cell_nodes(row, &mut cells);
		let mut cell_start = row_start;
		for (index, cell) in cells.into_iter().enumerate() {
			if index > 0 {
				cell_start += DocLen::ONE;
			}
			placed.extend(ids_within(cell).map(|id| (id, cell_start)));
			cell_start += DocLen::of(&cell_text(cell));
		}
		row_start = cell_start + DocLen::ONE;
	}
	placed
}

/// The table's formulas in document order, each found in `display` after the one before, which is the order the cells are read in. One `display` doesn't show, as in a row past a summary line, is left out.
fn place_formulas(table: ego_tree::NodeRef<'_, Node>, display: &str) -> Vec<TableFormula> {
	let mut placed = Vec::new();
	let mut searched = 0;
	for node in table.descendants() {
		let Node::Element(element) = node.value() else { continue };
		if !is_dom_formula(element) {
			continue;
		}
		let formula = ElementRef::wrap(node).expect("an element node wraps as an element");
		let mathml = formula.html();
		let Some(text) = formula_text(&mathml, element.attr("alttext"), || formula.text().collect()) else { continue };
		let Some(found) = display[searched..].find(&text) else { continue };
		let start = searched + found;
		searched = start + text.len();
		let ids = node
			.descendants()
			.filter_map(|descendant| match descendant.value() {
				Node::Element(element) => element.attr("id").or_else(|| element.attr("name")).map(str::to_string),
				_ => None,
			})
			.collect();
		placed.push(TableFormula { offset: DocLen::of(&display[..start]), text, mathml, ids });
	}
	placed
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableCell {
	pub text: String,
	pub is_header: bool,
	pub row: usize,
	pub column: usize,
	pub row_span: usize,
	pub column_span: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableGrid {
	/// Only a `<caption>`; unlike the table's display caption, never its first row.
	pub caption: String,
	/// Each cell once, at the row and column it starts in, in reading order.
	pub cells: Vec<TableCell>,
	pub row_count: usize,
	pub column_count: usize,
	/// The leading rows that name the columns below them.
	pub header_row_count: usize,
}

impl TableGrid {
	#[must_use]
	pub fn row_text(&self, row: usize) -> String {
		let cells: Vec<&str> = self
			.cells
			.iter()
			.filter(|cell| cell.row == row && !cell.text.is_empty())
			.map(|cell| cell.text.as_str())
			.collect();
		cells.join(" ")
	}
}

/// The outermost table's cells placed on its grid, spans and all, or `None` when it has no rows.
#[must_use]
pub fn html_table_grid(html: &str) -> Option<TableGrid> {
	let fragment = Html::parse_fragment(html);
	let table = find_first_table(fragment.tree.root())?;
	let mut rows = Vec::new();
	collect_row_nodes(table, false, &mut rows);
	if rows.is_empty() {
		return None;
	}
	let mut occupied: Vec<Vec<bool>> = vec![Vec::new(); rows.len()];
	let mut cells = Vec::new();
	let mut header_rows = Vec::with_capacity(rows.len());
	for (row, &(node, in_head)) in rows.iter().enumerate() {
		let mut cell_nodes = Vec::new();
		collect_cell_nodes(node, &mut cell_nodes);
		header_rows.push(in_head || (!cell_nodes.is_empty() && cell_nodes.iter().all(|cell| is_element(*cell, "th"))));
		let mut column = 0;
		for cell in cell_nodes {
			while occupied[row].get(column).copied().unwrap_or(false) {
				column += 1;
			}
			let row_span = span(cell, "rowspan").min(rows.len() - row);
			let column_span = span(cell, "colspan");
			for taken in &mut occupied[row..row + row_span] {
				if taken.len() < column + column_span {
					taken.resize(column + column_span, false);
				}
				taken[column..column + column_span].fill(true);
			}
			cells.push(TableCell {
				text: cell_text(cell),
				is_header: in_head || is_element(cell, "th"),
				row,
				column,
				row_span,
				column_span,
			});
			column += column_span;
		}
	}
	let column_count = occupied.iter().map(Vec::len).max().unwrap_or(0).max(1);
	let header_row_count = header_rows.iter().take_while(|&&header| header).count();
	Some(TableGrid {
		caption: caption_element_text(table).unwrap_or_default(),
		cells,
		row_count: rows.len(),
		column_count,
		header_row_count,
	})
}

// A span past this is a broken attribute, not a table that wide.
const MAX_SPAN: usize = 1000;

fn span(cell: ego_tree::NodeRef<'_, Node>, attribute: &str) -> usize {
	let Node::Element(element) = cell.value() else { return 1 };
	element.attr(attribute).and_then(|value| value.trim().parse::<usize>().ok()).unwrap_or(1).clamp(1, MAX_SPAN)
}

fn is_element(node: ego_tree::NodeRef<'_, Node>, name: &str) -> bool {
	matches!(node.value(), Node::Element(element) if element.name() == name)
}

// These walks use a stack rather than recursion, as `collect_dom_text` does: a table's markup nests as deep as the file says.
fn collect_row_nodes<'a>(
	node: ego_tree::NodeRef<'a, Node>,
	in_head: bool,
	rows: &mut Vec<(ego_tree::NodeRef<'a, Node>, bool)>,
) {
	let mut pending: Vec<_> = node.children().rev().map(|child| (child, in_head)).collect();
	while let Some((child, in_head)) = pending.pop() {
		if let Node::Element(element) = child.value() {
			match element.name() {
				"tr" => rows.push((child, in_head)),
				"table" => {}
				name => pending.extend(child.children().rev().map(|inner| (inner, in_head || name == "thead"))),
			}
		}
	}
}

fn collect_cell_nodes<'a>(node: ego_tree::NodeRef<'a, Node>, cells: &mut Vec<ego_tree::NodeRef<'a, Node>>) {
	let mut pending: Vec<_> = node.children().rev().collect();
	while let Some(child) = pending.pop() {
		if let Node::Element(element) = child.value() {
			match element.name() {
				"td" | "th" => cells.push(child),
				"table" => {}
				_ => pending.extend(child.children().rev()),
			}
		}
	}
}

fn find_first_table(node: ego_tree::NodeRef<'_, Node>) -> Option<ego_tree::NodeRef<'_, Node>> {
	let mut pending: Vec<_> = node.children().rev().collect();
	while let Some(child) = pending.pop() {
		if let Node::Element(element) = child.value() {
			if element.name() == "table" {
				return Some(child);
			}
			pending.extend(child.children().rev());
		}
	}
	None
}

fn collect_rows(node: ego_tree::NodeRef<'_, Node>, rows: &mut Vec<String>) {
	let mut pending: Vec<_> = node.children().rev().collect();
	while let Some(child) = pending.pop() {
		if let Node::Element(element) = child.value() {
			match element.name() {
				"tr" => rows.push(collect_row(child)),
				// A nested table's rows belong to a cell, not this grid: skip them here.
				"table" => {}
				_ => pending.extend(child.children().rev()),
			}
		}
	}
}

fn collect_row(row: ego_tree::NodeRef<'_, Node>) -> String {
	let mut cells: Vec<String> = Vec::new();
	collect_cells(row, &mut cells);
	cells.join("\t")
}

fn collect_cells(node: ego_tree::NodeRef<'_, Node>, cells: &mut Vec<String>) {
	let mut pending: Vec<_> = node.children().rev().collect();
	while let Some(child) = pending.pop() {
		if let Node::Element(element) = child.value() {
			match element.name() {
				"td" | "th" => cells.push(cell_text(child)),
				// A nested table inside a row (but outside a cell) is not part of this grid.
				"table" => {}
				_ => pending.extend(child.children().rev()),
			}
		}
	}
}

fn cell_text(cell: ego_tree::NodeRef<'_, Node>) -> String {
	let mut raw = String::new();
	collect_dom_text(cell, &mut raw, true);
	let collapsed = collapse_whitespace(&raw);
	let trimmed = trim_string(&collapsed);
	trimmed.replace(['\t', '\n'], " ")
}

/// `br_as_space` keeps text either side of a `<br>` from gluing together in table cells.
/// A formula contributes the text the reading buffer shows for it, since its descendant text would concatenate every token and repeat any TeX annotation.
/// A stack rather than recursion, for the same reason as the converter's own walk: some pages nest thousands deep.
pub(crate) fn collect_dom_text(node: ego_tree::NodeRef<'_, Node>, buffer: &mut String, br_as_space: bool) {
	let mut pending = vec![node];
	while let Some(node) = pending.pop() {
		match node.value() {
			Node::Text(text) => buffer.push_str(&text.text),
			Node::Element(element) if is_dom_formula(element) => {
				let formula = ElementRef::wrap(node).expect("an element node wraps as an element");
				if let Some(text) = formula_text(&formula.html(), element.attr("alttext"), || formula.text().collect())
				{
					buffer.push_str(&text);
				}
			}
			Node::Element(element) => {
				if br_as_space && element.name() == "br" {
					buffer.push(' ');
				}
				pending.extend(node.children().rev());
			}
			_ => {}
		}
	}
}

#[cfg(test)]
mod tests;

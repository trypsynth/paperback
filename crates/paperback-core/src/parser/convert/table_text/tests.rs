use std::collections::HashMap;

use super::*;

#[test]
fn two_by_two_table_is_tab_and_newline_separated() {
	let html = "<table><tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr></table>";
	assert_eq!(html_table_to_tsv(html), "a\tb\nc\td");
}

#[test]
fn header_row_cells_are_included() {
	let html = "<table><tr><th>H1</th><th>H2</th></tr><tr><td>v1</td><td>v2</td></tr></table>";
	assert_eq!(html_table_to_tsv(html), "H1\tH2\nv1\tv2");
}

#[test]
fn empty_cells_produce_empty_strings_between_tabs() {
	let html = "<table><tr><td></td><td>b</td></tr></table>";
	assert_eq!(html_table_to_tsv(html), "\tb");
}

#[test]
fn nested_table_is_flattened_to_text() {
	let html = "<table><tr><td>outer<table><tr><td>inner</td></tr></table></td><td>x</td></tr></table>";
	assert_eq!(html_table_to_tsv(html), "outerinner\tx");
}

#[test]
fn embedded_tab_and_newline_collapse_to_single_space() {
	let html = "<table><tr><td>a\t\nb</td></tr></table>";
	assert_eq!(html_table_to_tsv(html), "a b");
}

#[test]
fn entities_decoded_and_br_becomes_space() {
	let html = "<table><tr><td>1 &lt; 2 &amp; 3<br/>line2</td></tr></table>";
	assert_eq!(html_table_to_tsv(html), "1 < 2 & 3 line2");
}

#[test]
fn empty_table_yields_empty_string() {
	assert_eq!(html_table_to_tsv("<table></table>"), "");
}

#[test]
fn html_table_to_display_inline_2x2_table() {
	let html = "<table><tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr></table>";
	assert_eq!(html_table_to_display(html, true), "a\tb\nc\td");
}

#[test]
fn html_table_to_display_placeholder_2x2_table() {
	let html = "<table><tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr></table>";
	assert_eq!(html_table_to_display(html, false), "[Table]: a b");
}

#[test]
fn html_table_to_display_placeholder_single_cell() {
	let html = "<table><tr><td>x</td></tr></table>";
	assert_eq!(html_table_to_display(html, false), "[Table]: x");
}

#[test]
fn html_table_to_display_placeholder_empty_table() {
	let html = "<table></table>";
	assert_eq!(html_table_to_display(html, false), "[Table]");
}

#[test]
fn html_table_to_display_inline_empty_table() {
	let html = "<table></table>";
	assert_eq!(html_table_to_display(html, true), "");
}

#[test]
fn html_table_to_display_placeholder_header_body_table() {
	let html = "<table><tr><th>H1</th><th>H2</th></tr><tr><td>v1</td><td>v2</td></tr></table>";
	assert_eq!(html_table_to_display(html, false), "[Table]: H1 H2");
}

#[test]
fn table_caption_prefers_caption_element() {
	let html = "<table><caption>Cap</caption><tr><td>row</td></tr></table>";
	assert_eq!(table_caption_from_html(html), Some("Cap".to_string()));
}

#[test]
fn table_caption_falls_back_to_first_row() {
	let html = "<table><tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr></table>";
	assert_eq!(table_caption_from_html(html), Some("a b".to_string()));
}

#[test]
fn table_caption_returns_none_for_empty_table() {
	assert_eq!(table_caption_from_html("<table></table>"), None);
}

#[test]
fn table_lines_preserve_empty_rows_and_report_their_length() {
	let (lines, length) = display_lines_and_length("a\tb\n\tc");
	assert_eq!(lines, vec!["a\tb".to_string(), "\tc".to_string()]);
	assert_eq!(length, 7);
}

#[test]
fn table_lines_handle_empty_display_text() {
	let (lines, length) = display_lines_and_length("");
	assert!(lines.is_empty());
	assert_eq!(length, 0);
}

#[test]
fn table_render_bundle_includes_caption_lines_and_length() {
	let bundle = table_render_bundle("<table><caption>Cap</caption><tr><td>a</td><td>b</td></tr></table>", true);
	assert_eq!(bundle.caption, "Cap");
	assert_eq!(bundle.lines, vec!["a\tb".to_string()]);
	assert_eq!(bundle.length, 4);
}

/// The shape of Qt's reference tables, whose rows carry the ids that links elsewhere lead to.
#[test]
fn table_render_bundle_places_ids_at_their_cells() {
	let html = r#"<table id="vars"><caption id="cap">Variables</caption><thead><tr><th>Name</th><th>Use</th></tr></thead><tr id="row"><td>QT_ONE</td><td><span id="one"></span>First</td></tr><tr><td><span id="two"></span>QT_TWO</td><td>Second <a name="more">more</a></td></tr></table>"#;
	let ids: HashMap<String, DocLen> = table_render_bundle(html, true).ids.into_iter().collect();
	// "Name\tUse\n" is 9, "QT_ONE\tFirst\n" 13.
	let at = |id: &str| ids[id].get();
	assert_eq!((at("vars"), at("cap")), (0, 0));
	assert_eq!((at("row"), at("one")), (9, 16));
	assert_eq!((at("two"), at("more")), (22, 29));
	let summarized: HashMap<String, DocLen> = table_render_bundle(html, false).ids.into_iter().collect();
	assert!(summarized.len() == 6 && summarized.values().all(|offset| offset.get() == 0));
}

#[test]
fn table_render_bundle_falls_back_to_default_caption() {
	let bundle = table_render_bundle("<table></table>", true);
	assert_eq!(bundle.caption, "table");
	assert!(bundle.lines.is_empty());
	assert_eq!(bundle.length, 0);
}

#[test]
fn build_html_table_from_grid_2x2() {
	let rows = vec![vec!["a".to_string(), "b".to_string()], vec!["c".to_string(), "d".to_string()]];
	assert_eq!(
		build_html_table_from_grid(&rows),
		"<table border=\"1\"><tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr></table>"
	);
	assert_eq!(html_table_to_tsv(&build_html_table_from_grid(&rows)), "a\tb\nc\td");
}

#[test]
fn build_html_table_from_grid_keeps_markup_characters_as_text() {
	let rows = vec![vec!["a<b".to_string(), "&lt;".to_string()]];
	assert_eq!(html_table_to_tsv(&build_html_table_from_grid(&rows)), "a<b	&lt;");
}

#[test]
fn build_html_table_from_grid_empty() {
	assert_eq!(build_html_table_from_grid(&[]), "<table border=\"1\"></table>");
}

#[test]
fn build_html_table_from_grid_empty_cell() {
	let rows = vec![vec![String::new(), "b".to_string()]];
	assert_eq!(build_html_table_from_grid(&rows), "<table border=\"1\"><tr><td></td><td>b</td></tr></table>");
}

#[test]
fn table_grid_places_spanning_cells_and_skips_the_columns_they_cover() {
	let grid = html_table_grid(
		"<table><tr><td rowspan=\"2\">a</td><td>b</td></tr><tr><td>c</td></tr><tr><td colspan=\"2\">d</td></tr></table>",
	)
	.unwrap();
	let placed: Vec<(&str, usize, usize, usize, usize)> = grid
		.cells
		.iter()
		.map(|cell| (cell.text.as_str(), cell.row, cell.column, cell.row_span, cell.column_span))
		.collect();
	assert_eq!(placed, vec![("a", 0, 0, 2, 1), ("b", 0, 1, 1, 1), ("c", 1, 1, 1, 1), ("d", 2, 0, 1, 2)]);
	assert_eq!((grid.row_count, grid.column_count, grid.header_row_count), (3, 2, 0));
}

#[test]
fn table_grid_counts_thead_and_all_th_rows_as_headers_and_keeps_only_a_real_caption() {
	let grid = html_table_grid(
		"<table><thead><tr><td>Name</td></tr></thead><tr><th>Sub</th></tr><tr><th>Row</th><td>1</td></tr></table>",
	)
	.unwrap();
	assert_eq!(grid.header_row_count, 2);
	assert!(grid.cells[0].is_header);
	assert_eq!(grid.caption, "");
	assert_eq!(
		html_table_grid("<table><caption> Sales </caption><tr><td>x</td></tr></table>").unwrap().caption,
		"Sales"
	);
}

#[test]
fn table_grid_clamps_a_row_span_past_the_last_row_and_has_none_without_rows() {
	let grid = html_table_grid("<table><tr><td rowspan=\"9\">a</td></tr></table>").unwrap();
	assert_eq!(grid.cells[0].row_span, 1);
	assert!(html_table_grid("<table></table>").is_none());
	assert_eq!(grid.row_text(0), "a");
}

#[test]
fn a_table_nested_past_the_stack_is_still_found() {
	let depth = 30_000;
	let html =
		format!("{}<table><tr><td>a</td><td>b</td></tr></table>{}", "<div>".repeat(depth), "</div>".repeat(depth));
	assert_eq!(html_table_to_tsv(&html), "a\tb");
	assert_eq!(html_table_grid(&html).map(|grid| grid.row_text(0)), Some("a b".to_string()));
}

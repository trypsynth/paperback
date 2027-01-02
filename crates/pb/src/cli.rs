use std::path::PathBuf;

use clap::{Parser, ValueEnum};
use paperback_core::{
	document::PageLayout,
	export::{
		brf::{DEFAULT_CELLS_PER_LINE, DEFAULT_LINES_PER_PAGE},
		ebraille::is_copyright_date,
	},
};

#[derive(Parser)]
#[command(name = "pb", version = env!("PB_DISPLAY_VERSION"), about = "Convert any document to text, HTML, Markdown, or braille")]
pub struct Cli {
	/// Input document files, patterns or http(s) links. `*` and `?` are expanded, so the same command line works on Windows. Quote a link that holds ? or &
	#[arg(required_unless_present_any = ["list_formats", "list_braille_tables", "list_encodings", "files_from"], num_args = 1..)]
	pub input: Vec<PathBuf>,
	/// Also convert the documents listed in this file, one path per line; `-` reads the list from stdin. Spaces around a name are removed, blank lines and lines starting with # are skipped, and patterns are not expanded
	#[arg(long, value_name = "FILE")]
	pub files_from: Option<PathBuf>,
	/// List the formats pb can read, and the extensions it knows them by
	#[arg(long)]
	pub list_formats: bool,
	/// List the braille tables for --braille-table
	#[arg(long)]
	pub list_braille_tables: bool,
	/// The braille table to translate to braille with for --format brf or ebraille, and to back-translate Braille Ready Files and PEF books with, such as en-us-g2.ctb, used even for a book that names or looks to be in another code (default: en-ueb-g2.ctb, Unified English Braille grade 2, or EBAE for an English book in EBAE)
	#[arg(long, value_name = "TABLE")]
	pub braille_table: Option<String>,
	/// Keep braille books in braille, as Unicode braille, instead of back-translating them to print. --braille-table still says which braille a BRF is written in
	#[arg(long)]
	pub keep_braille: bool,
	/// How many cells a line of braille holds, for --format brf; 0 puts each paragraph on one line, without pages, for a braille display that wraps lines itself
	#[arg(long, value_name = "CELLS", default_value_t = DEFAULT_CELLS_PER_LINE)]
	pub cells_per_line: usize,
	/// How many lines a page of braille holds, for --format brf; 0 doesn't divide the braille into pages
	#[arg(long, value_name = "LINES", default_value_t = DEFAULT_LINES_PER_PAGE)]
	pub lines_per_page: usize,
	/// The book's title, for --format ebraille, instead of the document's own
	#[arg(long)]
	pub title: Option<String>,
	/// The book's author, for --format ebraille, instead of the document's own. Needed for a document that doesn't name one
	#[arg(long)]
	pub author: Option<String>,
	/// The copyright date of the book being put into braille, for --format ebraille, which has to have it: a year such as 2004, or 2004-10 or 2004-10-31
	#[arg(long, value_name = "DATE", required_if_eq("format", "ebraille"), value_parser = copyright_date)]
	pub copyright_date: Option<String>,
	/// The person or organization making the braille, for --format ebraille, which has to have it
	#[arg(long, value_name = "NAME", required_if_eq("format", "ebraille"))]
	pub producer: Option<String>,
	/// Say in the book that it isn't the whole of the original, for --format ebraille
	#[arg(long)]
	pub incomplete: bool,
	/// List the encodings text files can be read in, for --encoding
	#[arg(long)]
	pub list_encodings: bool,
	/// The character encoding to read plain text, HTML, Markdown and reStructuredText files in, such as windows-1250, instead of detecting it
	#[arg(long, value_name = "ENCODING")]
	pub encoding: Option<String>,
	/// The language to read a book in when it holds versions in several, as a tag such as en or pt-BR, instead of the system's. A book with no version in it is read in its default one
	#[arg(long, value_name = "LANGUAGE")]
	pub language: Option<String>,
	/// Output format
	#[arg(short, long, default_value = "text")]
	pub format: Format,
	/// Write output to a file instead of stdout. Only for a single input; use --output-dir for several
	#[arg(short, long, conflicts_with = "output_dir")]
	pub output: Option<PathBuf>,
	/// Write one file per input into this folder, named after each document
	#[arg(long)]
	pub output_dir: Option<PathBuf>,
	/// Replace an output file that is already there, rather than leaving it alone
	#[arg(long)]
	pub force: bool,
	/// Password for encrypted documents (omit to be prompted interactively)
	#[arg(short, long)]
	pub password: Option<String>,
	/// Convert only these pages of every input, as ranges: 5-10, 55, 80-end (comma or semicolon separated)
	#[arg(long, conflicts_with_all = ["lines", "percent"])]
	pub pages: Option<String>,
	/// Convert only these lines of every input, as ranges: 1-50, 120, 200-end (comma or semicolon separated)
	#[arg(long, conflicts_with_all = ["pages", "percent"])]
	pub lines: Option<String>,
	/// Convert only these percentages of every input, as ranges: 0-25, 50-end (comma or semicolon separated)
	#[arg(long, conflicts_with_all = ["pages", "lines"])]
	pub percent: Option<String>,
	/// Keep the headers and footers a document repeats from page to page, which are taken out by default as the app does
	#[arg(long)]
	pub keep_repeated: bool,
	/// Read the text off pages that are a picture and nothing else, as Batch OCR does
	#[arg(long)]
	pub ocr_image_pages: bool,
	/// Read the text off pages that already have text, for a text layer worth replacing
	#[arg(long, conflicts_with_all = ["lines", "percent"])]
	pub ocr_text_pages: bool,
	/// Print document metadata instead of content
	#[arg(short, long)]
	pub metadata: bool,
	/// Never ask: exit with code 2 instead of prompting for a password, and refuse a link that gets a security warning instead of asking whether to download it (useful for batch processing)
	#[arg(long)]
	pub no_prompt: bool,
	/// The largest document to download from a link, in MB
	#[arg(long, value_name = "MB", default_value_t = 512)]
	pub max_download_size: u64,
	/// How PDF and XPS pages are put in reading order: automatic follows the document's tags where it has them and joins wrapped lines into paragraphs; columns finds the columns from where the text sits, for documents read out of order; lines does the same but keeps every line separate (for code listings, poetry and clauses); drawn-lines keeps every line separate in the document's own order, without looking for columns, which keeps a table's wrapped cells together
	#[arg(long, value_enum, default_value_t = Layout::Automatic)]
	pub layout: Layout,
	/// The same as --layout drawn-lines, from before there was --layout
	#[arg(long, hide = true, conflicts_with = "layout")]
	pub no_join_paragraphs: bool,
	/// Print paperback-core's parser log output to stderr (set `RUST_LOG` for finer control)
	#[arg(short, long)]
	pub verbose: bool,
	/// How many documents to convert at once when there are several; 0, the default, means one per processor and 1 converts them in turn, reporting in the order given. Downloads, password prompts and OCR still take one document at a time
	#[arg(short, long, value_name = "N", default_value_t = 0)]
	pub jobs: usize,
}

fn copyright_date(text: &str) -> Result<String, &'static str> {
	if is_copyright_date(text) { Ok(text.to_owned()) } else { Err("write it as 2004, 2004-10 or 2004-10-31") }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, ValueEnum)]
pub enum Layout {
	Automatic,
	Columns,
	Lines,
	DrawnLines,
}

impl Cli {
	#[must_use]
	pub const fn page_layout(&self) -> PageLayout {
		match self.layout {
			_ if self.no_join_paragraphs => PageLayout::DrawnLines,
			Layout::Automatic => PageLayout::Automatic,
			Layout::Columns => PageLayout::Columns,
			Layout::Lines => PageLayout::Lines,
			Layout::DrawnLines => PageLayout::DrawnLines,
		}
	}
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, ValueEnum)]
pub enum Format {
	#[value(alias = "txt")]
	Text,
	#[value(alias = "htm")]
	Html,
	#[value(alias = "md")]
	Markdown,
	/// Braille in North American Braille ASCII, for an embosser or a braille display
	Brf,
	/// An eBraille publication (.ebrl), which a braille display or reading app lays out itself
	#[value(alias = "ebrl")]
	Ebraille,
}

impl Format {
	#[must_use]
	pub const fn extension(self) -> &'static str {
		match self {
			Self::Text => "txt",
			Self::Html => "html",
			Self::Markdown => "md",
			Self::Brf => "brf",
			Self::Ebraille => "ebrl",
		}
	}
}

#[cfg(test)]
mod tests {
	use clap::CommandFactory;

	use super::*;

	fn parse(args: &[&str]) -> Cli {
		Cli::try_parse_from(args).expect("parse args")
	}

	/// clap only reports definition mistakes like conflicting flags at runtime.
	#[test]
	fn the_command_definition_is_valid() {
		Cli::command().debug_assert();
	}

	#[test]
	fn input_is_required() {
		assert!(Cli::try_parse_from(["pb"]).is_err(), "input path must be required");
	}

	#[test]
	fn listing_the_formats_needs_no_input() {
		let cli = parse(&["pb", "--list-formats"]);
		assert!(cli.list_formats);
		assert_eq!(cli.input, Vec::<PathBuf>::new());
	}

	#[test]
	fn defaults_to_text_output_on_stdout() {
		let cli = parse(&["pb", "book.epub"]);
		assert_eq!(cli.input, [PathBuf::from("book.epub")]);
		assert!(matches!(cli.format, Format::Text));
		assert!(cli.output.is_none());
		assert!(cli.output_dir.is_none());
		assert!(!cli.force);
		assert!(cli.password.is_none());
		assert!(!cli.metadata);
		assert!(!cli.no_prompt);
		assert_eq!(cli.page_layout(), PageLayout::Automatic);
		assert!(!cli.verbose);
		assert_eq!(cli.jobs, 0, "as many at once as there are processors unless asked");
	}

	#[test]
	fn reads_how_many_documents_to_convert_at_once() {
		assert_eq!(parse(&["pb", "a.epub", "-j", "4"]).jobs, 4);
		assert_eq!(parse(&["pb", "a.epub", "--jobs", "0"]).jobs, 0);
		assert!(Cli::try_parse_from(["pb", "a.epub", "--jobs", "-1"]).is_err());
	}

	#[test]
	fn takes_several_inputs() {
		let cli = parse(&["pb", "a.epub", "b.pdf", "c.docx"]);
		assert_eq!(cli.input, [PathBuf::from("a.epub"), PathBuf::from("b.pdf"), PathBuf::from("c.docx")]);
	}

	/// So `inputs` can expand it and say why when it matches nothing.
	#[test]
	fn a_pattern_reaches_the_parser_whole() {
		assert_eq!(parse(&["pb", "*.pdf"]).input, [PathBuf::from("*.pdf")]);
		assert_eq!(parse(&["pb", "books/*/ch?.epub"]).input, [PathBuf::from("books/*/ch?.epub")]);
	}

	#[test]
	fn reads_the_output_directory_and_the_force_flag() {
		let cli = parse(&["pb", "a.epub", "--output-dir", "out", "--force"]);
		assert_eq!(cli.output_dir, Some(PathBuf::from("out")));
		assert!(cli.force);
		assert!(!parse(&["pb", "a.epub", "--output-dir", "out"]).force);
	}

	#[test]
	fn the_force_flag_is_accepted_wherever_the_output_goes() {
		assert!(parse(&["pb", "a.epub", "-o", "out.txt", "--force"]).force);
		assert!(parse(&["pb", "a.epub", "-o", "out.txt", "-f", "md", "--force"]).force);
		assert!(parse(&["pb", "a.epub", "--output-dir", "out", "--force"]).force);
		assert!(!parse(&["pb", "a.epub", "-o", "out.txt"]).force);
	}

	#[test]
	fn a_named_file_and_an_output_directory_are_mutually_exclusive() {
		assert!(Cli::try_parse_from(["pb", "a.epub", "-o", "out.txt", "--output-dir", "out"]).is_err());
	}

	#[test]
	fn accepts_the_verbose_flag() {
		assert!(parse(&["pb", "b.epub", "-v"]).verbose);
		assert!(parse(&["pb", "b.epub", "--verbose"]).verbose);
	}

	#[test]
	fn accepts_format_names_and_their_aliases() {
		assert!(matches!(parse(&["pb", "b.epub", "--format", "html"]).format, Format::Html));
		assert!(matches!(parse(&["pb", "b.epub", "--format", "htm"]).format, Format::Html));
		assert!(matches!(parse(&["pb", "b.epub", "-f", "markdown"]).format, Format::Markdown));
		assert!(matches!(parse(&["pb", "b.epub", "-f", "md"]).format, Format::Markdown));
		assert!(matches!(parse(&["pb", "b.epub", "-f", "txt"]).format, Format::Text));
	}

	#[test]
	fn rejects_an_unknown_format() {
		assert!(Cli::try_parse_from(["pb", "b.epub", "--format", "pdf"]).is_err());
	}

	#[test]
	fn reads_the_remaining_options() {
		let cli = parse(&["pb", "b.docx", "-o", "out.txt", "-p", "hunter2", "--metadata", "--no-prompt"]);
		assert_eq!(cli.output, Some(PathBuf::from("out.txt")));
		assert_eq!(cli.password.as_deref(), Some("hunter2"));
		assert!(cli.metadata);
		assert!(cli.no_prompt);
	}

	#[test]
	fn accepts_an_encoding() {
		assert_eq!(parse(&["pb", "old.txt", "--encoding", "windows-1250"]).encoding.as_deref(), Some("windows-1250"));
		assert!(parse(&["pb", "--list-encodings"]).list_encodings);
	}

	#[test]
	fn accepts_a_braille_table() {
		assert_eq!(
			parse(&["pb", "book.brf", "--braille-table", "en-us-g2.ctb"]).braille_table.as_deref(),
			Some("en-us-g2.ctb")
		);
		assert!(parse(&["pb", "--list-braille-tables"]).list_braille_tables);
		assert!(parse(&["pb", "book.brf", "--keep-braille"]).keep_braille);
	}

	#[test]
	fn reads_the_size_of_a_braille_page() {
		let cli = parse(&["pb", "b.epub", "-f", "brf"]);
		assert_eq!((cli.format, cli.cells_per_line, cli.lines_per_page), (Format::Brf, 40, 25));
		let ebraille = ["pb", "b.epub", "-f", "ebraille", "--producer", "Quiet Press"];
		assert!(Cli::try_parse_from(ebraille).is_err(), "it has no copyright date");
		let dated = |date: &str| Cli::try_parse_from(ebraille.into_iter().chain(["--copyright-date", date]));
		assert_eq!(dated("2004-10").map(|cli| cli.copyright_date).ok(), Some(Some("2004-10".to_owned())));
		assert!(dated("October 2004").is_err());
		let cli = parse(&["pb", "b.epub", "-f", "brf", "--cells-per-line", "0", "--lines-per-page", "28"]);
		assert_eq!((cli.cells_per_line, cli.lines_per_page), (0, 28));
	}

	#[test]
	fn reads_the_page_layout() {
		assert_eq!(parse(&["pb", "b.pdf", "--layout", "columns"]).page_layout(), PageLayout::Columns);
		assert_eq!(parse(&["pb", "b.pdf", "--no-join-paragraphs"]).page_layout(), PageLayout::DrawnLines);
		assert_eq!(parse(&["pb", "b.pdf", "--layout", "drawn-lines"]).page_layout(), PageLayout::DrawnLines);
	}

	/// Parsed later, so a bad one gets its error from the code that knows what a page is.
	#[test]
	fn the_pages_flag_is_handed_over_whole() {
		assert_eq!(parse(&["pb", "b.pdf", "--pages", "5-10,80-end"]).pages.as_deref(), Some("5-10,80-end"));
		assert_eq!(parse(&["pb", "b.pdf"]).pages, None);
	}

	#[test]
	fn rereading_text_pages_is_refused_for_parts_of_pages() {
		assert!(Cli::try_parse_from(["pb", "b.pdf", "--lines", "1-5", "--ocr-text-pages"]).is_err());
		assert!(Cli::try_parse_from(["pb", "b.pdf", "--percent", "0-10", "--ocr-text-pages"]).is_err());
		assert!(Cli::try_parse_from(["pb", "b.pdf", "--pages", "1-2", "--ocr-text-pages"]).is_ok());
	}

	#[test]
	fn the_lines_and_percent_flags_are_handed_over_whole() {
		assert_eq!(parse(&["pb", "b.txt", "--lines", "1-10,50-end"]).lines.as_deref(), Some("1-10,50-end"));
		assert_eq!(parse(&["pb", "b.txt", "--percent", "10-25,80-end"]).percent.as_deref(), Some("10-25,80-end"));
		assert!(Cli::try_parse_from(["pb", "b.pdf", "--pages", "1-2", "--lines", "1-5"]).is_err());
		assert!(Cli::try_parse_from(["pb", "b.pdf", "--pages", "1-2", "--percent", "0-10"]).is_err());
		assert!(Cli::try_parse_from(["pb", "b.pdf", "--lines", "1-5", "--percent", "0-10"]).is_err());
	}

	/// pb has always taken running heads out as the app does, so scripts written against it keep getting the same text.
	#[test]
	fn repeated_lines_are_taken_out_unless_asked_to_keep_them() {
		assert!(!parse(&["pb", "b.pdf"]).keep_repeated);
		assert!(!parse(&["pb", "b.pdf", "--pages", "1-5"]).keep_repeated);
		assert!(parse(&["pb", "b.pdf", "--keep-repeated"]).keep_repeated);
	}

	#[test]
	fn accepts_a_language() {
		assert_eq!(parse(&["pb", "b.epub"]).language, None);
		assert_eq!(parse(&["pb", "b.epub", "--language", "pt-BR"]).language.as_deref(), Some("pt-BR"));
	}

	/// Checked against the argument list, since sample command lines would pass with a flag they never spell out.
	#[test]
	fn no_flag_offers_the_ocr_placeholder() {
		let flags: Vec<String> =
			Cli::command().get_arguments().filter_map(|arg| arg.get_long().map(str::to_string)).collect();
		assert!(
			!flags.iter().any(|flag| flag.contains("placeholder")),
			"pb offers a flag for the OCR instruction itself: {flags:?}"
		);
		assert!(flags.contains(&"ocr-image-pages".to_string()), "the flag that reads scanned pages is gone: {flags:?}");
		assert!(flags.contains(&"ocr-text-pages".to_string()), "the flag that re-reads text pages is gone: {flags:?}");
	}

	#[test]
	fn accepts_the_ocr_image_pages_flag() {
		assert!(!parse(&["pb", "b.pdf"]).ocr_image_pages);
		assert!(parse(&["pb", "b.pdf", "--ocr-image-pages"]).ocr_image_pages);
	}

	#[test]
	fn either_page_flag_can_be_given_on_its_own() {
		let images = parse(&["pb", "b.pdf", "--ocr-image-pages"]);
		assert!(images.ocr_image_pages);
		assert!(!images.ocr_text_pages);

		let text = parse(&["pb", "b.pdf", "--ocr-text-pages"]);
		assert!(text.ocr_text_pages);
		assert!(!text.ocr_image_pages);

		let both = parse(&["pb", "b.pdf", "--ocr-image-pages", "--ocr-text-pages"]);
		assert!(both.ocr_image_pages);
		assert!(both.ocr_text_pages);

		assert!(!parse(&["pb", "b.pdf"]).ocr_image_pages);
		assert!(!parse(&["pb", "b.pdf"]).ocr_text_pages);
	}

	#[test]
	fn downloads_are_limited_to_512_mb_unless_told_otherwise() {
		assert_eq!(parse(&["pb", "https://example.org/a.pdf"]).max_download_size, 512);
		assert_eq!(parse(&["pb", "https://example.org/a.pdf", "--max-download-size", "2048"]).max_download_size, 2048);
	}

	#[test]
	fn a_list_of_inputs_can_be_named_with_or_without_typed_ones() {
		let cli = parse(&["pb", "--files-from", "-", "--output-dir", "out"]);
		assert_eq!(cli.files_from, Some(PathBuf::from("-")));
		assert_eq!(cli.input, Vec::<PathBuf>::new());
		let cli = parse(&["pb", "a.epub", "--files-from", "list.txt"]);
		assert_eq!(cli.files_from, Some(PathBuf::from("list.txt")));
		assert_eq!(cli.input, [PathBuf::from("a.epub")]);
		assert!(parse(&["pb", "a.epub"]).files_from.is_none());
	}

	#[test]
	fn treats_awkward_paths_as_input() {
		let cli = parse(&["pb", "--", "-weird name.txt"]);
		assert_eq!(cli.input, [PathBuf::from("-weird name.txt")]);
	}

	#[test]
	fn every_format_names_its_files() {
		assert_eq!(Format::Text.extension(), "txt");
		assert_eq!(Format::Html.extension(), "html");
		assert_eq!(Format::Markdown.extension(), "md");
		assert_eq!(Format::Brf.extension(), "brf");
		assert_eq!(Format::Ebraille.extension(), "ebrl");
		let mut extensions = [Format::Text, Format::Html, Format::Markdown, Format::Brf, Format::Ebraille]
			.map(Format::extension)
			.to_vec();
		extensions.sort_unstable();
		extensions.dedup();
		assert_eq!(extensions.len(), 5, "two formats would write over each other's names");
	}
}

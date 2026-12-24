//! Packaging scripts read these statics too, to generate file associations.

use bitflags::bitflags;

bitflags! {
	/// The reader offers navigation by these, so a flag belongs here when the format can carry the feature, whether or not a given document uses it.
	#[derive(Debug, Clone, Copy, PartialEq, Eq)]
	pub struct ParserFlags: u32 {
		const NONE = 0;
		const SUPPORTS_SECTIONS = 1 << 0;
		const SUPPORTS_TOC = 1 << 1;
		const SUPPORTS_PAGES = 1 << 2;
		const SUPPORTS_LISTS = 1 << 3;
		const SUPPORTS_IMAGES = 1 << 4;
		const SUPPORTS_FIGURES = 1 << 5;
		const SUPPORTS_AUDIO = 1 << 6;
		/// A bare text file, which the reader can say the encoding of.
		const SUPPORTS_TEXT_ENCODING = 1 << 7;
	}
}

/// Every format is offered in "Open with" for its extensions without asking; these decide whether setup also offers to make Paperback its default app.
pub struct InstallerMeta {
	pub offered_as_default: bool,
	pub default_checked: bool,
}

impl InstallerMeta {
	/// Kept to a few common formats, since a box for each of thirty-odd formats buried the ones people want.
	pub const OPEN_WITH: Self = Self { offered_as_default: false, default_checked: false };
	/// For a format another app likely opens already, such as a browser for PDFs.
	pub const OFFERED: Self = Self { offered_as_default: true, default_checked: false };
	pub const CHECKED: Self = Self { offered_as_default: true, default_checked: true };
}

pub struct FormatMeta {
	pub name: &'static str,
	pub extensions: &'static [&'static str],
	/// Never `application/zip`: several formats share `.zip`, which gets its own standalone association.
	pub mime_types: &'static [&'static str],
	pub flags: ParserFlags,
	pub installer: InstallerMeta,
}

macro_rules! formats {
	(@installer) => { InstallerMeta::OPEN_WITH };
	(@installer $installer:ident) => { InstallerMeta::$installer };
	($(
		$(#[$attr:meta])*
		$konst:ident {
			name: $name:literal,
			extensions: [$($ext:literal),+ $(,)?],
			mime_types: [$($mime:literal),+ $(,)?],
			flags: $($flag:ident)|+
			$(, installer: $installer:ident)?
			$(,)?
		}
	),+ $(,)?) => {
		$(
			$(#[$attr])*
			pub static $konst: FormatMeta = FormatMeta {
				name: $name,
				extensions: &[$($ext),+],
				mime_types: &[$($mime),+],
				flags: ParserFlags::NONE $(.union(ParserFlags::$flag))+,
				installer: formats!(@installer $($installer)?),
			};
		)+

		/// Order matters: parsers are registered in it.
		pub static ALL: &[&FormatMeta] = &[$(&$konst),+];
	};
}

formats! {
	/// Not named like [`CBZ`], since the installer builds a task name from it; no brackets, since the open dialog adds the extensions in brackets.
	CBR {
		name: "RAR comic book archives",
		extensions: ["cbr"],
		mime_types: ["application/vnd.comicbook-rar"],
		flags: SUPPORTS_PAGES | SUPPORTS_IMAGES,
	},
	/// Opened as a zip copy of itself, so it holds what a zip can: one book or several, a DAISY book, an audiobook in parts. The flags are those of the formats that claim `.zip`.
	RAR {
		name: "RAR archives",
		extensions: ["rar"],
		mime_types: ["application/vnd.rar", "application/x-rar-compressed"],
		flags: SUPPORTS_SECTIONS | SUPPORTS_TOC | SUPPORTS_LISTS | SUPPORTS_PAGES | SUPPORTS_IMAGES,
	},
	CBZ {
		name: "Comic book archives",
		extensions: ["cbz"],
		mime_types: ["application/vnd.comicbook+zip"],
		flags: SUPPORTS_PAGES | SUPPORTS_IMAGES | SUPPORTS_TOC,
	},
	CHM {
		name: "Compiled HTML Help files",
		extensions: ["chm"],
		mime_types: ["application/x-chm"],
		flags: SUPPORTS_TOC | SUPPORTS_LISTS | SUPPORTS_SECTIONS | SUPPORTS_IMAGES | SUPPORTS_FIGURES,
	},
	HLP {
		name: "WinHelp files",
		extensions: ["hlp"],
		mime_types: ["application/winhlp"],
		flags: SUPPORTS_TOC | SUPPORTS_SECTIONS | SUPPORTS_IMAGES,
	},
	/// OS/2 application help shares WinHelp's `.hlp`, and the WinHelp parser hands it over, so only books' `.inf` is claimed here; Windows setup files share that and open as text.
	OS2_HELP {
		name: "OS/2 help files",
		extensions: ["inf"],
		mime_types: ["application/x-os2-inf"],
		flags: SUPPORTS_TOC | SUPPORTS_SECTIONS | SUPPORTS_IMAGES,
	},
	/// Qt Compressed Help, as `qhelpgenerator` builds it for Qt Assistant and Qt Creator.
	/// `application/x-qt-qch` isn't a registered freedesktop.org type, so the Linux setup installs a shared-mime-info entry for it.
	QCH {
		name: "Qt Compressed Help files",
		extensions: ["qch"],
		mime_types: ["application/x-qt-qch"],
		flags: SUPPORTS_TOC | SUPPORTS_LISTS | SUPPORTS_SECTIONS | SUPPORTS_IMAGES | SUPPORTS_FIGURES,
	},
	/// Books saved by QRead, a discontinued reader; often the only copy left of a book it opened.
	/// `application/x-qread` isn't a registered freedesktop.org type, so the Linux setup installs a shared-mime-info entry for it.
	QRD {
		name: "QRead books",
		extensions: ["qrd"],
		mime_types: ["application/x-qread"],
		flags: SUPPORTS_TOC | SUPPORTS_SECTIONS | SUPPORTS_PAGES,
	},
	/// Books scanned with Kurzweil 1000, which kept each page's recognised text and the book's nested bookmarks in an OLE compound file.
	/// `application/x-kurzweil-kes` isn't a registered freedesktop.org type, so the Linux setup installs a shared-mime-info entry for it.
	KES {
		name: "Kurzweil 1000 books",
		extensions: ["kes"],
		mime_types: ["application/x-kurzweil-kes"],
		flags: SUPPORTS_TOC | SUPPORTS_PAGES,
	},
	/// Declared ahead of [`WORD`] so it gets first crack at the `.zip` both claim.
	/// `application/x-daisy-opf` isn't a registered freedesktop.org type, so the Linux setup installs a shared-mime-info entry for it.
	DAISY {
		name: "DAISY Books",
		extensions: ["opf", "zip"],
		mime_types: ["application/x-daisy-opf"],
		flags: SUPPORTS_SECTIONS | SUPPORTS_TOC | SUPPORTS_LISTS | SUPPORTS_PAGES,
	},
	/// NLS BARD's braille books, a zip or a folder of BRF volumes with a braille package. After [`DAISY`], which keeps `.zip`'s association, and turns down a zip that's no DAISY book.
	BARD_BRAILLE {
		name: "BARD braille books",
		extensions: ["bopf", "zip"],
		mime_types: ["application/x-bopf+xml"],
		flags: SUPPORTS_PAGES | SUPPORTS_TOC,
	},
	WORD {
		name: "Word Documents",
		extensions: ["docx", "docm", "doc", "dotx", "dotm", "dot", "zip"],
		mime_types: ["application/vnd.openxmlformats-officedocument.wordprocessingml.document", "application/msword"],
		flags: SUPPORTS_TOC | SUPPORTS_SECTIONS | SUPPORTS_LISTS | SUPPORTS_PAGES | SUPPORTS_IMAGES,
	},
	/// An EPUB 3 in braille, read back into print with the braille table its package names. Ahead of [`EPUB`], so an unpacked one's `.opf` is taken as braille before the EPUB parser would show its braille as it is.
	EBRAILLE {
		name: "eBraille books",
		extensions: ["ebrl", "opf"],
		mime_types: ["application/ebrl+zip"],
		flags: SUPPORTS_SECTIONS | SUPPORTS_TOC | SUPPORTS_LISTS | SUPPORTS_PAGES | SUPPORTS_IMAGES | SUPPORTS_FIGURES,
	},
	/// `.opf` is an unpacked EPUB's package document, which DAISY and eBraille, declared ahead, decline.
	EPUB {
		name: "EPUB Books",
		extensions: ["epub", "opf"],
		mime_types: ["application/epub+zip"],
		flags: SUPPORTS_SECTIONS | SUPPORTS_TOC | SUPPORTS_LISTS | SUPPORTS_PAGES | SUPPORTS_IMAGES | SUPPORTS_FIGURES,
		installer: CHECKED,
	},
	FB2 {
		name: "FictionBook Documents",
		extensions: ["fb2", "zip"],
		mime_types: ["application/x-fictionbook+xml"],
		flags: SUPPORTS_TOC | SUPPORTS_SECTIONS,
	},
	HTML {
		name: "HTML Files",
		extensions: ["htm", "html", "shtml", "xhtml", "htmlz", "zip"],
		mime_types: ["text/html", "application/xhtml+xml"],
		flags: SUPPORTS_TOC | SUPPORTS_LISTS | SUPPORTS_TEXT_ENCODING,
	},
	PDF {
		name: "PDF Documents",
		extensions: ["pdf"],
		mime_types: ["application/pdf"],
		flags: SUPPORTS_PAGES | SUPPORTS_TOC | SUPPORTS_LISTS | SUPPORTS_IMAGES | SUPPORTS_FIGURES,
		installer: OFFERED,
	},
	/// `gz` is claimed for installed pages like `printf.3.gz`; the parser checks what is inside, so other gzipped files are turned away.
	MAN {
		name: "Manual pages",
		extensions: ["man", "roff", "gz", "1", "2", "3", "4", "5", "6", "7", "8", "9"],
		mime_types: ["application/x-troff-man", "text/troff"],
		flags: SUPPORTS_TOC | SUPPORTS_LISTS,
	},
	/// Installed manuals are gzipped and split, `find.info.gz` and `find.info-1.gz`, which the parser recognizes by name rather than by extension.
	INFO {
		name: "GNU Info Manuals",
		extensions: ["info"],
		mime_types: ["application/x-info"],
		flags: SUPPORTS_TOC | SUPPORTS_LISTS,
	},
	/// Back-translated to print with the reader's braille table. Duxbury and `MicroBraille` write the same braille ASCII as `.brl`.
	BRF {
		name: "Braille Ready Files",
		extensions: ["brf", "brl"],
		mime_types: ["application/x-brf"],
		flags: SUPPORTS_PAGES,
	},
	PEF {
		name: "Portable Embosser Format",
		extensions: ["pef"],
		mime_types: ["application/x-pef+xml"],
		flags: SUPPORTS_PAGES | SUPPORTS_TOC,
	},
	/// Japanese braille, back-translated to kana with MOMO's table rather than the reader's liblouis one.
	BES {
		name: "BES Braille Files",
		extensions: ["bes", "bet"],
		mime_types: ["application/x-bes"],
		flags: SUPPORTS_PAGES,
	},
	MARKDOWN {
		name: "Markdown Files",
		extensions: ["md", "markdown", "mdx", "mdown", "mdwn", "mkd", "mkdn", "mkdown", "ronn"],
		mime_types: ["text/markdown"],
		flags: SUPPORTS_TOC | SUPPORTS_LISTS | SUPPORTS_TEXT_ENCODING,
	},
	M4B {
		name: "M4B Audiobooks",
		extensions: ["m4b", "m4a"],
		mime_types: ["audio/x-m4b", "audio/mp4"],
		flags: SUPPORTS_SECTIONS | SUPPORTS_TOC | SUPPORTS_AUDIO,
	},
	MP3 {
		name: "MP3 Audiobooks",
		extensions: ["mp3"],
		mime_types: ["audio/mpeg"],
		flags: SUPPORTS_SECTIONS | SUPPORTS_TOC | SUPPORTS_AUDIO,
	},
	AUDIO {
		name: "Audio Files",
		extensions: ["ogg", "oga", "opus", "flac", "wav", "aif", "aiff"],
		mime_types: ["audio/ogg", "audio/opus", "audio/x-opus+ogg", "audio/flac", "audio/wav", "audio/aiff"],
		flags: SUPPORTS_SECTIONS | SUPPORTS_TOC | SUPPORTS_AUDIO,
	},
	MOBI {
		name: "MOBI Books",
		extensions: ["mobi", "azw", "azw3", "prc"],
		mime_types: ["application/x-mobipocket-ebook", "application/vnd.amazon.ebook"],
		// Only KF8 books carry the EPUB file boundaries that sections come from; older Mobipocket ones produce none.
		flags: SUPPORTS_TOC | SUPPORTS_LISTS | SUPPORTS_SECTIONS,
	},
	FODP {
		name: "Flat OpenDocument Presentations",
		extensions: ["fodp"],
		mime_types: ["application/vnd.oasis.opendocument.presentation-flat-xml"],
		flags: SUPPORTS_IMAGES,
	},
	ODP {
		name: "OpenDocument Presentations",
		extensions: ["odp"],
		mime_types: ["application/vnd.oasis.opendocument.presentation"],
		flags: SUPPORTS_IMAGES,
	},
	FODT {
		name: "Flat OpenDocument Text Files",
		extensions: ["fodt"],
		mime_types: ["application/vnd.oasis.opendocument.text-flat-xml"],
		flags: SUPPORTS_TOC | SUPPORTS_IMAGES,
	},
	ODT {
		name: "OpenDocument Text Files",
		extensions: ["odt", "ott"],
		mime_types: ["application/vnd.oasis.opendocument.text"],
		flags: SUPPORTS_TOC | SUPPORTS_IMAGES,
	},
	POWERPOINT {
		name: "PowerPoint Presentations",
		extensions: ["pptx", "pptm", "ppt"],
		mime_types: ["application/vnd.openxmlformats-officedocument.presentationml.presentation", "application/vnd.ms-powerpoint"],
		flags: SUPPORTS_TOC,
	},
	RST {
		name: "reStructuredText Files",
		extensions: ["rst", "rest"],
		mime_types: ["text/x-rst"],
		flags: SUPPORTS_TOC | SUPPORTS_LISTS | SUPPORTS_TEXT_ENCODING,
	},
	RTF {
		name: "RTF Documents",
		extensions: ["rtf"],
		mime_types: ["application/rtf", "text/rtf"],
		flags: SUPPORTS_PAGES,
	},
	TEXT {
		name: "Text Files",
		extensions: ["txt", "log"],
		mime_types: ["text/plain"],
		flags: SUPPORTS_TEXT_ENCODING,
	},
	/// Real `.wri` files are mostly RTF or plain text that the parser routes elsewhere, so the flags stay `NONE` rather than over-promise.
	WRI {
		name: "Windows Write Documents",
		extensions: ["wri"],
		mime_types: ["application/x-mswrite"],
		flags: NONE,
	},
	XPS {
		name: "XPS Documents",
		extensions: ["xps", "oxps"],
		mime_types: ["application/vnd.ms-xpsdocument", "application/oxps"],
		flags: SUPPORTS_PAGES | SUPPORTS_TOC | SUPPORTS_LISTS,
	},
}

/// The extensions `format` is associated with: those no format declared before it also claims, so an extension several formats open, such as `.opf` for DAISY, eBraille and EPUB books, is associated once, by the first. `.zip` is the first claimer's too, though installers give it a task of its own.
#[must_use]
pub fn associated_extensions(format: &FormatMeta) -> Vec<&'static str> {
	format
		.extensions
		.iter()
		.copied()
		.filter(|ext| {
			ALL.iter().find(|other| other.extensions.contains(ext)).is_some_and(|first| first.name == format.name)
		})
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn all_lists_every_declared_format_once() {
		let mut names: Vec<&str> = ALL.iter().map(|format| format.name).collect();
		let count = names.len();
		names.sort_unstable();
		names.dedup();
		assert_eq!(names.len(), count, "format names must be unique");
	}

	#[test]
	fn the_linux_desktop_entry_lists_every_mime_type() {
		let entry = include_str!("../../../paperback.desktop");
		let line = entry.lines().find_map(|line| line.strip_prefix("MimeType=")).expect("a MimeType line");
		let listed: Vec<&str> = line.split(';').collect();
		for format in ALL {
			for mime in format.mime_types {
				assert!(listed.contains(mime), "{}: '{mime}' is missing from paperback.desktop", format.name);
			}
		}
	}

	#[test]
	fn extensions_are_lowercase_and_dotless() {
		for format in ALL {
			for ext in format.extensions {
				assert!(!ext.starts_with('.'), "{}: extension '{ext}' must not include the dot", format.name);
				assert_eq!(**ext, ext.to_ascii_lowercase(), "{}: extension '{ext}' must be lowercase", format.name);
			}
		}
	}

	#[test]
	fn mime_types_are_present_and_never_the_shared_zip_type() {
		for format in ALL {
			assert!(!format.mime_types.is_empty(), "{}: must declare at least one MIME type", format.name);
			for mime in format.mime_types {
				assert!(mime.contains('/'), "{}: '{mime}' doesn't look like a MIME type", format.name);
				assert_ne!(
					*mime, "application/zip",
					"{}: application/zip belongs to the standalone zip task",
					format.name
				);
			}
		}
	}

	/// An unpacked EPUB or eBraille book opens by its `.opf`, but installing Paperback must not take `.opf` from DAISY, which has always held it, nor make Paperback its default handler through EPUB's checkbox.
	#[test]
	fn opf_is_associated_through_daisy_alone() {
		assert_eq!(associated_extensions(&DAISY), ["opf", "zip"]);
		assert_eq!(associated_extensions(&EBRAILLE), ["ebrl"]);
		assert_eq!(associated_extensions(&EPUB), ["epub"]);
		assert_eq!(associated_extensions(&WORD), ["docx", "docm", "doc", "dotx", "dotm", "dot"]);
	}

	#[test]
	fn xps_covers_both_generations_of_the_format() {
		assert_eq!(XPS.extensions, ["xps", "oxps"]);
		assert_eq!(XPS.mime_types, ["application/vnd.ms-xpsdocument", "application/oxps"]);
		assert_eq!(XPS.flags, ParserFlags::SUPPORTS_PAGES | ParserFlags::SUPPORTS_TOC | ParserFlags::SUPPORTS_LISTS);
	}

	#[test]
	fn declared_flags_and_installer_settings_survive_the_macro() {
		assert_eq!(RTF.flags, ParserFlags::SUPPORTS_PAGES);
		assert_eq!(TEXT.flags, ParserFlags::SUPPORTS_TEXT_ENCODING);
		assert_eq!(WRI.flags, ParserFlags::NONE);
		assert!(HTML.flags.contains(ParserFlags::SUPPORTS_TOC | ParserFlags::SUPPORTS_LISTS));
		assert_eq!(M4B.flags, ParserFlags::SUPPORTS_SECTIONS | ParserFlags::SUPPORTS_TOC | ParserFlags::SUPPORTS_AUDIO);
		assert!(!HTML.flags.contains(ParserFlags::SUPPORTS_PAGES));
		assert!(!TEXT.installer.offered_as_default, "unspecified installer settings default to OPEN_WITH");
		assert!(EPUB.installer.offered_as_default && EPUB.installer.default_checked);
		assert!(PDF.installer.offered_as_default && !PDF.installer.default_checked);
	}

	/// A `.shtml` page is HTML with server-side includes already filled in by the server, as on old sites such as sfw.org (#1310). A `.zip` of pages is a newspaper, as RNIB sends them, and `.htmlz` is a book Calibre zipped.
	#[test]
	fn html_covers_server_side_include_pages_and_zips_of_pages() {
		assert_eq!(HTML.extensions, ["htm", "html", "shtml", "xhtml", "htmlz", "zip"]);
	}

	/// The Word parser marks lists, their items and pages, and the mobile apps only offer those to step through for a format that claims them.
	#[test]
	fn word_documents_offer_list_and_page_navigation() {
		assert!(WORD.flags.contains(ParserFlags::SUPPORTS_LISTS | ParserFlags::SUPPORTS_PAGES));
	}
}

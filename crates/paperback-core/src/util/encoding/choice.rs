use encoding_rs::Encoding;

use super::decode_cp437;
use crate::t;

const CP437: &str = "IBM437";

/// A character encoding the reader can say a text document is in, since detection can only guess (#1340).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextEncoding(&'static str);

impl TextEncoding {
	/// In the order the apps list them.
	pub const ALL: [Self; 24] = [
		Self("UTF-8"),
		Self("UTF-16LE"),
		Self("UTF-16BE"),
		Self("windows-1252"),
		Self("windows-1250"),
		Self("ISO-8859-2"),
		Self("windows-1251"),
		Self("KOI8-R"),
		Self("KOI8-U"),
		Self("IBM866"),
		Self("windows-1253"),
		Self("windows-1254"),
		Self("windows-1257"),
		Self("windows-1255"),
		Self("windows-1256"),
		Self("windows-874"),
		Self("windows-1258"),
		Self("Shift_JIS"),
		Self("EUC-JP"),
		Self("GB18030"),
		Self("Big5"),
		Self("EUC-KR"),
		Self("ISO-8859-15"),
		Self(CP437),
	];

	/// Takes the other names an encoding goes by too, such as `cp1250` and `latin2`.
	#[must_use]
	pub fn for_name(name: &str) -> Option<Self> {
		let name = name.trim();
		let standard = match Encoding::for_label(name.as_bytes()).map(Encoding::name) {
			// GB18030 reads everything GBK does.
			Some("GBK") => "GB18030",
			Some(standard) => standard,
			None if ["cp437", "437"].iter().any(|alias| name.eq_ignore_ascii_case(alias)) => CP437,
			None => name,
		};
		Self::ALL.into_iter().find(|encoding| encoding.0.eq_ignore_ascii_case(standard))
	}

	/// What it is saved as, and what `pb` takes.
	#[must_use]
	pub const fn name(self) -> &'static str {
		self.0
	}

	#[must_use]
	pub fn label(self) -> String {
		match self.0 {
			"UTF-16LE" => "UTF-16 LE".to_string(),
			"UTF-16BE" => "UTF-16 BE".to_string(),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"windows-1252" => t("Western European (Windows-1252)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"windows-1250" => t("Central European (Windows-1250)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"ISO-8859-2" => t("Central European (ISO-8859-2)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"windows-1251" => t("Cyrillic (Windows-1251)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"KOI8-R" => t("Russian (KOI8-R)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"KOI8-U" => t("Ukrainian (KOI8-U)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document; DOS is the operating system
			"IBM866" => t("Cyrillic, DOS (CP866)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"windows-1253" => t("Greek (Windows-1253)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"windows-1254" => t("Turkish (Windows-1254)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"windows-1257" => t("Baltic (Windows-1257)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"windows-1255" => t("Hebrew (Windows-1255)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"windows-1256" => t("Arabic (Windows-1256)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"windows-874" => t("Thai (Windows-874)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"windows-1258" => t("Vietnamese (Windows-1258)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"Shift_JIS" => t("Japanese (Shift_JIS)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"EUC-JP" => t("Japanese (EUC-JP)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"GB18030" => t("Simplified Chinese (GB18030, GBK)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"Big5" => t("Traditional Chinese (Big5)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"EUC-KR" => t("Korean (EUC-KR)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document
			"ISO-8859-15" => t("Western European (ISO-8859-15)"),
			// TRANSLATORS: A character encoding the reader can choose for a text document; DOS is the operating system
			CP437 => t("Western European, DOS (CP437)"),
			name => name.to_string(),
		}
	}

	/// The reader's word is taken over everything the file says, except that its own byte order mark isn't text.
	#[must_use]
	pub fn decode(self, bytes: &[u8]) -> String {
		Encoding::for_label(self.0.as_bytes())
			.map_or_else(|| decode_cp437(bytes), |encoding| encoding.decode_with_bom_removal(bytes).0.into_owned())
	}
}

#[cfg(test)]
mod tests {
	use rstest::rstest;

	use super::*;

	#[test]
	fn every_encoding_is_found_by_its_name_and_has_a_decoder() {
		for encoding in TextEncoding::ALL {
			assert_eq!(TextEncoding::for_name(encoding.name()), Some(encoding));
			let known = Encoding::for_label(encoding.name().as_bytes()).map(Encoding::name);
			assert!(
				known.map_or_else(|| encoding.name() == CP437, |known| known.eq_ignore_ascii_case(encoding.name())),
				"{}",
				encoding.name()
			);
		}
	}

	#[rstest]
	#[case("cp1250", Some("windows-1250"))]
	#[case("latin2", Some("ISO-8859-2"))]
	#[case(" utf8 ", Some("UTF-8"))]
	#[case("gbk", Some("GB18030"))]
	#[case("CP437", Some("IBM437"))]
	#[case("klingon", None)]
	#[case("", None)]
	fn an_encoding_goes_by_its_other_names_too(#[case] name: &str, #[case] expected: Option<&str>) {
		assert_eq!(TextEncoding::for_name(name).map(TextEncoding::name), expected);
	}

	#[rstest]
	#[case("windows-1250", b"\xAFycie", "Życie")]
	#[case("ISO-8859-2", b"\xB1", "ą")]
	#[case("KOI8-R", b"\xCD\xC9\xD2", "мир")]
	#[case("IBM437", b"f\x81r", "für")]
	#[case("UTF-16LE", b"\xFF\xFEH\x00i\x00", "Hi")]
	#[case("UTF-16BE", b"\x00H\x00i", "Hi")]
	#[case("UTF-8", b"\xEF\xBB\xBFHi", "Hi")]
	// Valid UTF-8, but the reader said otherwise.
	#[case("windows-1252", "é".as_bytes(), "Ã©")]
	fn text_is_read_in_the_encoding_chosen(#[case] name: &str, #[case] bytes: &[u8], #[case] expected: &str) {
		assert_eq!(TextEncoding::for_name(name).unwrap().decode(bytes), expected);
	}
}

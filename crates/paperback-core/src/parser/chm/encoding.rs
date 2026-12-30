use encoding_rs::Encoding;

/// HTML Help Workshop writes a non-Western contents file in ASCII with each code-page byte as the same-numbered Latin-1 entity, so `&Iuml;&eth;` in a Russian book is windows-1251 for "Пр", not "Ïð".
pub(super) fn reinterpret_latin1(text: &str, encoding: &'static Encoding) -> Option<String> {
	if text.is_ascii() {
		return None;
	}
	let bytes = text.chars().map(|c| u8::try_from(u32::from(c)).ok()).collect::<Option<Vec<u8>>>()?;
	Some(encoding.decode_without_bom_handling(&bytes).0.into_owned())
}

#[cfg(test)]
mod tests {
	use rstest::rstest;

	use super::*;
	use crate::util::encoding::decode_html;

	/// The Russian textbook this came from (archive.org item B-001-003-927) declares windows-1251 in every page and Russian as its language, and came out entirely as Windows-1252 mojibake.
	#[test]
	fn a_russian_page_is_decoded_as_cyrillic() {
		let (bytes, _, _) = encoding_rs::WINDOWS_1251.encode("<p>Москва 1994</p>");
		assert_eq!(decode_html(&bytes, Some(encoding_rs::WINDOWS_1251)), "<p>Москва 1994</p>");
	}

	#[test]
	fn a_page_charset_wins_over_the_book_language() {
		let (bytes, _, _) = encoding_rs::WINDOWS_1253
			.encode("<meta http-equiv=\"Content-Type\" content=\"text/html; charset=windows-1253\"><p>Αθήνα</p>");
		assert!(decode_html(&bytes, Some(encoding_rs::WINDOWS_1251)).ends_with("<p>Αθήνα</p>"));
	}

	#[test]
	fn a_false_utf8_claim_falls_back_to_the_book_language() {
		let (bytes, _, _) = encoding_rs::WINDOWS_1251.encode("<meta charset=\"utf-8\"><p>Москва</p>");
		assert!(decode_html(&bytes, Some(encoding_rs::WINDOWS_1251)).ends_with("<p>Москва</p>"));
	}

	#[test]
	fn latin1_entities_are_read_as_the_book_code_page() {
		assert_eq!(reinterpret_latin1("[Ïðåäèñëîâèå]", encoding_rs::WINDOWS_1251).as_deref(), Some("[Предисловие]"));
	}

	#[rstest]
	#[case("Contents")]
	#[case("Предисловие")]
	fn names_not_spelled_in_latin1_are_left_alone(#[case] name: &str) {
		assert_eq!(reinterpret_latin1(name, encoding_rs::WINDOWS_1251), None);
	}

	#[test]
	fn valid_utf8_is_kept_whatever_the_language() {
		assert_eq!(decode_html("Москва".as_bytes(), Some(encoding_rs::GBK)), "Москва");
	}

	#[test]
	fn an_unknown_language_still_detects_gbk() {
		let (bytes, _, _) = encoding_rs::GBK.encode("你好，世界。这是一个测试。");
		assert_eq!(decode_html(&bytes, None), "你好，世界。这是一个测试。");
	}
}

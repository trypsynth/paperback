use super::{DocumentSession, SearchOptionsFfi, SearchResultFfi};
use crate::{
	document::DocPos,
	reader_core::{SearchOptions, reader_search_with_wrap},
};

#[cfg_attr(feature = "uniffi", uniffi::export)]
impl DocumentSession {
	// `query: String` (not `&str`) because that is the signature UniFFI generates for.
	#[must_use]
	#[expect(clippy::needless_pass_by_value, reason = "UniFFI hands strings over by value")]
	pub fn search_ffi(&self, query: String, start_position: DocPos, options: SearchOptionsFfi) -> SearchResultFfi {
		let mut search_options = SearchOptions::empty();
		if options.match_case {
			search_options.insert(SearchOptions::MATCH_CASE);
		}
		if options.whole_word {
			search_options.insert(SearchOptions::WHOLE_WORD);
		}
		if options.regex {
			search_options.insert(SearchOptions::REGEX);
		}
		if options.forward {
			search_options.insert(SearchOptions::FORWARD);
		}
		let result = reader_search_with_wrap(&self.handle.document().buffer, &query, start_position, search_options);
		SearchResultFfi { found: result.found, wrapped: result.wrapped, position: result.position }
	}
}

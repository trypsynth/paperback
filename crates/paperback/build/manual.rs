//! Shared with xtask, which renders the manual for the phone apps and the website.

/// Points the links within a translated page at its own headings. The Markdown keeps the English page's anchors, as a translation made again later would lose any others, so each is looked up by where its heading comes in `english`, the same page in English. A page whose headings aren't those of the English one, as when the English has changed since, is left as it is.
pub fn with_own_anchors(html: String, english: &str) -> String {
	let (from, to) = (headings(english), headings(&html));
	if !from.iter().map(|(level, _)| level).eq(to.iter().map(|(level, _)| level)) {
		return html;
	}
	// The table of contents is made from the page's own headings.
	let body = html.find("</nav>").unwrap_or_default();
	let mut out = html[..body].to_string();
	let mut pieces = html[body..].split(LINK);
	out.push_str(pieces.next().unwrap_or_default());
	for piece in pieces {
		out.push_str(LINK);
		let (anchor, rest) = piece.split_at(piece.find('"').unwrap_or_default());
		let own = from.iter().position(|(_, id)| *id == anchor).map_or(anchor, |index| to[index].1);
		out.push_str(own);
		out.push_str(rest);
	}
	out
}

const LINK: &str = "href=\"#";

/// The level and anchor of each heading, in order.
fn headings(html: &str) -> Vec<(&str, &str)> {
	html.split("<h")
		.skip(1)
		.filter_map(|piece| {
			let (level, rest) = piece.split_once(" id=\"")?;
			let (id, _) = rest.split_once('"')?;
			matches!(level, "1" | "2" | "3" | "4" | "5" | "6").then_some((level, id))
		})
		.collect()
}

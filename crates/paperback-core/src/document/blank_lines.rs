use super::{
	Marker,
	buffer::{DocumentBuffer, Edit, ReplaceOutcome},
	position::{DocLen, DocPos},
};

impl DocumentBuffer {
	/// Edits taking out each run of blank lines but its first `keep`, with their line breaks. A line of only spaces is blank too.
	pub(crate) fn blank_line_edits(&self, keep: usize) -> Vec<Edit> {
		let mut edits: Vec<Edit> = Vec::new();
		let mut line_start = 0;
		let mut blank = true;
		let mut run = 0;
		for (index, c) in self.content.chars().enumerate() {
			if c != '\n' {
				blank &= c.is_whitespace();
				continue;
			}
			run = if blank { run + 1 } else { 0 };
			if run > keep {
				let (start, end) = (DocPos::from_raw(line_start), DocPos::from_raw(index + 1));
				match edits.last_mut() {
					Some(last) if last.end == start => last.end = end,
					_ => edits.push(Edit { start, end, text: String::new() }),
				}
			}
			line_start = index + 1;
			blank = true;
		}
		edits
	}

	/// The outcome says where a place in the text as read went.
	pub(crate) fn drop_blank_lines(&mut self) -> ReplaceOutcome {
		let edits = self.blank_line_edits(0);
		move_past(&mut self.markers, &edits);
		self.replace_ranges(edits)
	}
}

/// Formatting can start on a blank line after another, as bold does on the heading after "Answers" ends its own; moved to the words after `edits`, rather than dropped with the lines.
pub(crate) fn move_past(markers: &mut Vec<Marker>, edits: &[Edit]) {
	markers.retain_mut(|marker| {
		let at = edits.partition_point(|edit| edit.end <= marker.position);
		let Some(edit) = edits.get(at).filter(|edit| edit.start < marker.position) else { return true };
		let skipped = edit.end - marker.position;
		if marker.length > DocLen::ZERO {
			if marker.length <= skipped {
				return false;
			}
			marker.length = marker.length - skipped;
		}
		marker.position = edit.end;
		true
	});
}

#[cfg(test)]
mod tests {
	use super::*;

	fn without(content: &str, keep: usize) -> String {
		let mut buffer = DocumentBuffer::with_content(content.to_string());
		buffer.replace_ranges(buffer.blank_line_edits(keep));
		buffer.content
	}

	#[test]
	fn one_blank_line_of_each_run_is_kept_when_asked_for() {
		assert_eq!(without("One.\n\n\n\n\nTwo.\n\nThree.\nFour.\n", 1), "One.\n\nTwo.\n\nThree.\nFour.\n");
		assert_eq!(without("\n\n\nTitle\n\n\n", 1), "\nTitle\n\n");
	}

	#[test]
	fn a_line_of_only_spaces_is_blank() {
		assert_eq!(without("Één.\n \n\t\n\u{a0}\nTwo.\n", 1), "Één.\n \nTwo.\n");
		assert_eq!(without("Één.\n \n\t\n  Two.\n", 0), "Één.\n  Two.\n");
	}

	#[test]
	fn every_blank_line_goes_when_none_is_kept() {
		assert_eq!(without("\n\nOne.\n\n\nTwo.\n\nThree.\n\n", 0), "One.\nTwo.\nThree.\n");
	}
}

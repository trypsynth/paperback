/// A, B, ... Z, AA, BB, ...: the letter repeats rather than counting on like a column name.
pub fn letters(value: i32) -> String {
	let Ok(n) = u32::try_from(value) else { return value.to_string() };
	if n == 0 {
		return value.to_string();
	}
	let letter = char::from_u32(u32::from(b'A') + (n - 1) % 26).unwrap_or('A');
	letter.to_string().repeat(((n - 1) / 26 + 1) as usize)
}

pub fn roman(value: i32) -> String {
	roman::to(value).unwrap_or_else(|| value.to_string())
}

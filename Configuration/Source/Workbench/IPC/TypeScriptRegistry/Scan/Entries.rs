//! # IPC::TypeScriptRegistry::Scan::Entries: scrape the Property: "wire" pairs out of a TS registry object

/// Scrape the `Property: "wire"` pairs out of a TS registry object.
///
/// The scanner reads one identifier, a colon, and one double-quoted literal.
/// Anything else - the `export default {` header, a spread, a computed key -
/// is skipped rather than guessed. Keys and wire strings are ASCII by
/// construction, so the byte-wise scan cannot split a character.
pub(crate) fn Fn(Source:&str) -> Vec<(String, String)> {

	let Body =
		C!(Take_Some_Or(super::Body::Fn(Source), Value, return Vec::new()));

	let Bytes = Body.as_bytes();

	let mut Entries:Vec<(String, String)> = Vec::new();

	let mut Index = 0usize;

	while Index < Bytes.len() {
		if !(Bytes[Index].is_ascii_alphabetic() || Bytes[Index] == b'_') {
			Index += 1;

			continue;
		}

		let KeyStart = Index;

		while Index < Bytes.len()

			&& (Bytes[Index].is_ascii_alphanumeric() || Bytes[Index] == b'_')

		{
			Index += 1;
		}

		let Key = &Body[KeyStart..Index];

		while Index < Bytes.len() && Bytes[Index].is_ascii_whitespace() {
			Index += 1;
		}

		if Index >= Bytes.len() || Bytes[Index] != b':' {
			continue;
		}

		Index += 1;

		while Index < Bytes.len() && Bytes[Index].is_ascii_whitespace() {
			Index += 1;
		}

		if Index >= Bytes.len() || Bytes[Index] != b'"' {
			continue;
		}

		Index += 1;

		let mut Wire = String::new();

		while Index < Bytes.len() {
			match Bytes[Index] {
				b'\\' => {
					Index += 1;

					if Index < Bytes.len() {
						Wire.push(Bytes[Index] as char);

						Index += 1;
					}
				},

				b'"' => {
					Index += 1;

					break;
				},

				Byte => {
					Wire.push(Byte as char);

					Index += 1;
				},
			}
		}

		Entries.push((Key.to_string(), Wire));
	}

	Entries
}

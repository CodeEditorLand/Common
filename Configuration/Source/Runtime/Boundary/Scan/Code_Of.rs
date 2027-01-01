//! # Common::Boundary::Scan::Code_Of: returns the code part of a line

/// Returns the code part of `Line`: everything before the first `//` that is
/// outside a string or char literal.
pub(super) fn Fn(Line: &str) -> &str {
	let Bytes = Line.as_bytes();

	let mut Index = 0usize;

	let mut InString = false;

	let mut Escape = false;

	while Index < Bytes.len() {
		let Byte = Bytes[Index];

		if InString {
			if Escape {
				Escape = false;
			} else if Byte == b'\\' {
				Escape = true;
			} else if Byte == b'"' {
				InString = false;
			}

			Index += 1;

			continue;
		}

		if Byte == b'"' {
			InString = true;

			Index += 1;

			continue;
		}

		if Byte == b'\'' {
			let Skip = match Bytes.get(Index + 1) {
				Some(&b'\\') => {
					let mut End = Index + 2;

					while End < Bytes.len() && Bytes[End] != b'\'' {
						End += 1;
					}

					if End < Bytes.len() { End - Index + 1 } else { 0 }
				},

				Some(_) if Bytes.get(Index + 2) == Some(&b'\'') => 3,

				_ => 0,
			};

			if Skip > 0 {
				Index += Skip;

				continue;
			}
		}

		if Byte == b'/' && Bytes.get(Index + 1) == Some(&b'/') {
			return &Line[..Index];
		}

		Index += 1;
	}

	Line
}

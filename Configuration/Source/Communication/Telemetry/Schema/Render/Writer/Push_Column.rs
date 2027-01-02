//! # Telemetry::Schema::Render::Writer::Push_Column: append one packed Rust numeric column declaration

/// Append one `&[u16]` column declaration, sixteen values per line.
pub fn Fn(Out: &mut String, Name: &str, Values: &[u16]) {
	let _ = write!(Out, "const {}:&[u16] = &[\n", Name);

	for Chunk in Values.chunks(16) {
		let _ = write!(Out, "\t");

		for (Index, Each) in Chunk.iter().enumerate() {
			if Index > 0 {
				let _ = write!(Out, ", ");
			}

			let _ = write!(Out, "{}", Each);
		}

		let _ = write!(Out, ",\n");
	}

	Out.push_str("];\n\n");
}

use std::fmt::Write;

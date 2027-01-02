//! # Transport::Policy::Render::Writer::RustColumn: append one packed Rust numeric column

/// Append one packed Rust numeric column, sixteen values per line.
pub fn Fn<T: std::fmt::Display>(
	Out: &mut String,

	Name: &str,

	Type: &str,

	Values: &[T],
) {
	Out.push_str("const ");

	Out.push_str(Name);

	Out.push_str(":&[");

	Out.push_str(Type);

	Out.push_str("] = &[\n");

	for Chunk in Values.chunks(16) {
		Out.push('\t');

		for (Position, Value) in Chunk.iter().enumerate() {
			if Position > 0 {
				Out.push_str(", ");
			}

			let _ = write!(Out, "{Value}");
		}

		Out.push_str(",\n");
	}

	Out.push_str("];\n\n");
}

use std::fmt::Write as _;

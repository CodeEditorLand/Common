//! # Telemetry::Schema::Render::Writer::Push_Pool: append one packed Rust string pool declaration

/// Append one `&[&'static str]` pool declaration, one value per line.
pub fn Fn(Out: &mut String, Name: &str, Values: &[String]) {
	let _ = write!(Out, "const {}:&[&'static str] = &[\n", Name);

	for Value in Values {
		let _ = write!(Out, "\t\"{}\",\n", Hosted::Escape::Rust::Fn(Value));
	}

	Out.push_str("];\n\n");
}

use std::fmt::Write;

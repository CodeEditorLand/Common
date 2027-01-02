//! # Telemetry::Schema::Render::Writer::Push_TypeScript_Pool: append one TypeScript string pool declaration

/// Append one TypeScript string-pool declaration.
pub fn Fn(Out: &mut String, Name: &str, Values: &[String]) {
	let _ = write!(Out, "const {} = [\n", Name);

	for Value in Values {
		let _ = write!(Out, "\t\"{}\",\n", Hosted::Escape::Rust::Fn(Value));
	}

	Out.push_str("] as const;\n\n");
}

use std::fmt::Write;

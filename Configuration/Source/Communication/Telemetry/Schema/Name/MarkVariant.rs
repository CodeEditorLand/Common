//! # Telemetry::Schema::Name::MarkVariant: canonical generated variant name for one browser mark id

/// Canonical generated variant name for one browser mark id.
pub fn Fn(ID: &str) -> String {
	let mut Variant = String::from("Mark");

	for Segment in ID
		.trim_start_matches("land:")
		.split(|C| C == ':' || C == '-' || C == '.')
	{
		if Segment.is_empty() {
			continue;
		}

		Variant.push_str(&Word::Fn(Segment));
	}

	Variant
}

use super::Word;

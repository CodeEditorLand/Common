//! # Telemetry::Schema::Vocabulary::PropertyType::AsStr: canonical lowercase property type word

impl super::Enum {
	/// Canonical lowercase word shared with both projections.
	pub fn AsStr(self) -> &'static str {
		match self {
			Self::String => "string",

			Self::Integer => "integer",

			Self::Boolean => "boolean",
		}
	}
}

//! # Telemetry::Schema::Vocabulary::Refusal::AsStr: canonical lowercase refusal word

impl super::Enum {
	/// Canonical lowercase kebab word shared with both projections.
	pub fn AsStr(self) -> &'static str {
		match self {
			Self::UnknownEvent => "unknown-event",

			Self::UnknownProperty => "unknown-property",

			Self::MissingProperty => "missing-property",

			Self::InvalidPropertyValue => "invalid-property-value",
		}
	}
}

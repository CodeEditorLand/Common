//! # Telemetry::Schema::Vocabulary::PropertyType::AsStr: canonical lowercase property type word

impl super::Enum {
	/// Canonical lowercase word shared with both projections.
	pub fn AsStr(self) -> &'static str { self.As_Str() }
}

//! # Telemetry::Schema::Vocabulary::Refusal::AsStr: canonical lowercase refusal word

impl super::Enum {
	/// Canonical lowercase kebab word shared with both projections.
	pub fn AsStr(self) -> &'static str { self.As_Str() }
}

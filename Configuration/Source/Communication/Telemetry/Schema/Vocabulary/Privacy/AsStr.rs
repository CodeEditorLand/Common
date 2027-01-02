//! # Telemetry::Schema::Vocabulary::Privacy::AsStr: canonical lowercase privacy word

impl super::Enum {
	/// Canonical lowercase word shared with both projections.
	pub fn AsStr(self) -> &'static str { self.As_Str() }
}

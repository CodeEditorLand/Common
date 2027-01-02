//! # Telemetry::Schema::Vocabulary::Privacy::AsStr: canonical lowercase privacy word

impl super::Enum {
	/// Canonical lowercase word shared with both projections.
	pub fn AsStr(self) -> &'static str {
		match self {
			Self::Public => "public",

			Self::Operational => "operational",

			Self::Identifier => "identifier",

			Self::Sensitive => "sensitive",
		}
	}
}

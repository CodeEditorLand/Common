//! # Telemetry::Schema::Vocabulary::Severity::AsStr: canonical lowercase severity word

impl super::Enum {
	/// Canonical lowercase word shared with both projections.
	pub fn AsStr(self) -> &'static str {
		match self {
			Self::Debug => "debug",

			Self::Info => "info",

			Self::Warn => "warn",

			Self::Error => "error",
		}
	}
}

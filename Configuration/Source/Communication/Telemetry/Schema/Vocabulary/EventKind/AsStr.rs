//! # Telemetry::Schema::Vocabulary::EventKind::AsStr: canonical lowercase event kind word

impl super::Enum {
	/// Canonical lowercase word shared with both projections.
	pub fn AsStr(self) -> &'static str {
		match self {
			Self::Span => "span",

			Self::Event => "event",

			Self::Mark => "mark",
		}
	}
}

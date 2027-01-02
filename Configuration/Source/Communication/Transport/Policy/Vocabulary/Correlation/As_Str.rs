//! # Transport::Policy::Vocabulary::Correlation::As_Str: canonical correlation spelling

impl super::Enum {
	/// Canonical correlation spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::RequestIdentifier => "requestIdentifier",

			Self::CorrelationID => "correlationID",

			Self::NumericID => "numericID",

			Self::MessageID => "messageID",

			Self::None => "none",
		}
	}
}

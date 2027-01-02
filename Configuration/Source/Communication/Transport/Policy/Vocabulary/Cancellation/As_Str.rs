//! # Transport::Policy::Vocabulary::Cancellation::As_Str: canonical cancellation spelling

impl super::Enum {
	/// Canonical cancellation spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::gRPCCancel => "gRPCCancel",

			Self::TauriCancelEnvelope => "tauriCancelEnvelope",

			Self::None => "none",
		}
	}
}

//! # Transport::Policy::Vocabulary::Framing::As_Str: canonical framing spelling

impl super::Enum {
	/// Canonical framing spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::gRPCLengthPrefixed => "gRPCLengthPrefixed",

			Self::LengthPrefixed => "lengthPrefixed",

			Self::StructuredMessage => "structuredMessage",
		}
	}
}

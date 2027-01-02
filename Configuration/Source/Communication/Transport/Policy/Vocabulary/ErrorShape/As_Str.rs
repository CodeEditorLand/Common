//! # Transport::Policy::Vocabulary::ErrorShape::As_Str: canonical error shape spelling

impl super::Enum {
	/// Canonical error shape spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::RPCError => "rpcError",

			Self::JSONError => "JSONError",

			Self::StructuredError => "structuredError",

			Self::OpaqueBytes => "opaqueBytes",
		}
	}
}

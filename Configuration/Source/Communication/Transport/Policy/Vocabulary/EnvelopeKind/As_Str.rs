//! # Transport::Policy::Vocabulary::EnvelopeKind::As_Str: canonical envelope kind spelling

impl super::Enum {
	/// Canonical envelope kind spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::Vine => "vine",

			Self::JSONRPC => "JSONRPC",

			Self::Tauri => "tauri",

			Self::JSONMessage => "JSONMessage",

			Self::OpaqueBytes => "opaqueBytes",
		}
	}
}

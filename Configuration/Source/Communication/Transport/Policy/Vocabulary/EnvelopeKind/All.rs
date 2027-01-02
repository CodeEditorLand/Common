//! # Transport::Policy::Vocabulary::EnvelopeKind::All: every envelope kind in table order

impl super::Enum {
	/// Every envelope kind in table order.
	pub const All: &'static [super::Enum] = &[
		super::Enum::Vine,
		super::Enum::JSONRPC,
		super::Enum::Tauri,
		super::Enum::JSONMessage,
		super::Enum::OpaqueBytes,
	];
}

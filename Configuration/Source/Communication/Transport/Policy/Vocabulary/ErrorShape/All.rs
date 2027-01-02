//! # Transport::Policy::Vocabulary::ErrorShape::All: every error shape in table order

impl super::Enum {
	/// Every error shape in table order.
	pub const All: &'static [super::Enum] = &[
		super::Enum::RPCError,
		super::Enum::JSONError,
		super::Enum::StructuredError,
		super::Enum::OpaqueBytes,
	];
}

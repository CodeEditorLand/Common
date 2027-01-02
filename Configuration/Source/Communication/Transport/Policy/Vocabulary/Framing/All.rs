//! # Transport::Policy::Vocabulary::Framing::All: every framing in table order

impl super::Enum {
	/// Every framing in table order.
	pub const All: &'static [super::Enum] = &[
		super::Enum::gRPCLengthPrefixed,
		super::Enum::LengthPrefixed,
		super::Enum::StructuredMessage,
	];
}

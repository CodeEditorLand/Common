//! # Transport::Policy::Vocabulary::Correlation::All: every correlation strategy in table order

impl super::Enum {
	/// Every correlation strategy in table order.
	pub const All: &'static [super::Enum] = &[
		super::Enum::RequestIdentifier,
		super::Enum::CorrelationID,
		super::Enum::NumericID,
		super::Enum::MessageID,
		super::Enum::None,
	];
}

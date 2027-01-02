//! # Transport::Policy::Vocabulary::Backpressure::All: every backpressure mode in table order

impl super::Enum {
	/// Every backpressure mode in table order.
	pub const All: &'static [super::Enum] =
		&[super::Enum::Bounded, super::Enum::DropOldest, super::Enum::None];
}

//! # Transport::Policy::Vocabulary::Coalescing::All: every coalescing mode in table order

impl super::Enum {
	/// Every coalescing mode in table order.
	pub const All: &'static [super::Enum] =
		&[super::Enum::MergeByKey, super::Enum::Bounded, super::Enum::None];
}

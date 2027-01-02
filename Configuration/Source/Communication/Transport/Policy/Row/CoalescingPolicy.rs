//! # Transport::Policy::Row::CoalescingPolicy: one coalescable channel policy row

/// One coalescable channel policy row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	/// The renderer event channel.
	pub Channel: &'static str,

	/// The merge mode.
	pub Mode: Coalescing::Enum,

	/// Maximum pending envelopes before the caller emits inline.
	pub Capacity: u32,

	/// Maximum delay from the first buffered event to its flush.
	pub WindowMilliseconds: u32,

	/// Maximum envelopes folded into one flush pass.
	pub MaxItems: u32,

	/// Maximum estimated payload bytes folded into one flush pass.
	pub MaxBytes: u32,
}

/// Every coalescable renderer channel row.
#[path = "CoalescingPolicy/Table.rs"]
pub mod Table;

use super::super::Vocabulary::Coalescing;

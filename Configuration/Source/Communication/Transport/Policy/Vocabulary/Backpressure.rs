//! # Transport::Policy::Vocabulary::Backpressure: what a slow consumer sees

/// What a slow consumer sees.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Enum {
	/// Bounded queue; admission refuses or waits at capacity.
	Bounded,

	/// Bounded queue; the oldest entry is evicted at capacity.
	DropOldest,

	/// No Land-level queue bound.
	None,
}

/// Every backpressure mode in table order.
#[path = "Backpressure/All.rs"]
pub mod All;

/// Canonical backpressure spelling.
#[path = "Backpressure/As_Str.rs"]
pub mod As_Str;

//! # Transport::Policy::Vocabulary::Coalescing: how repeated notifications may be folded

/// How repeated notifications may be folded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Enum {
	/// Merge consecutive events with the same key inside one bounded window.
	MergeByKey,

	/// A bounded notification queue folds batches before delivery.
	Bounded,

	/// No Land-level coalescing.
	None,
}

/// Every coalescing mode in table order.
#[path = "Coalescing/All.rs"]
pub mod All;

/// Canonical coalescing spelling.
#[path = "Coalescing/As_Str.rs"]
pub mod As_Str;

//! # Transport::Manifest::Lookup::Record: the validated, owned manifest catalog

/// The validated, owned manifest catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookupRecordRow {
	/// The manifest entries, in declaration order.
	pub Entries: Vec<Entry>,

	/// The manifest channels, in declaration order.
	pub Channels: Vec<Channel>,
}

/// Build a catalog after validating every row, id and channel reference.
pub mod Build;

/// ID lookups by entry, channel and numeric channel id.
pub mod Query;

/// Filtered entry and channel lists.
pub mod Filter;

use crate::Transport::Manifest::Entry::{Channel, Entry};

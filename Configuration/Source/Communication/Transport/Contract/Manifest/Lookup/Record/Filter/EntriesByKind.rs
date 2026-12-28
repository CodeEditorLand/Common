//! # Transport::Manifest::Lookup::Record::Filter::EntriesByKind: entries of one kind, in declaration order

impl super::super::Struct {

	/// Entries of one kind, in declaration order.
	pub fn EntriesByKind(&self, Kind:Kind) -> Vec<&Entry> {
		self.Entries.iter().filter(|Each| Each.Kind == Kind).collect()
	}
}

use crate::Transport::Manifest::Entry::{Entry, Kind};

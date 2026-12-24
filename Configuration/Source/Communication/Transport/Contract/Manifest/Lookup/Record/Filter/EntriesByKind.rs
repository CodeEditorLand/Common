//! # Transport::Manifest::Lookup::Record::Filter::EntriesByKind: entries of one kind, in declaration order

use crate::Transport::Manifest::Entry::{Entry, Kind};

impl super::super::Struct {
	/// Entries of one kind, in declaration order.
	pub fn EntriesByKind(&self, Kind:Kind::Enum) -> Vec<&Entry> {
		self.Entries.iter().filter(|Each| Each.Kind == Kind).collect()
	}
}

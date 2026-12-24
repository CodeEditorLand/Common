//! # Transport::Manifest::Lookup::Record::Filter::EntriesByWire: entries whose primary wire is a given wire

use crate::Transport::Manifest::Entry::{Entry, Wire};

impl super::super::Struct {
	/// Entries whose primary wire is `Wire`, in declaration order.
	pub fn EntriesByWire(&self, Wire:Wire::Enum) -> Vec<&Entry> {
		self.Entries.iter().filter(|Each| Each.Wire == Wire).collect()
	}
}

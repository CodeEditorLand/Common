//! # Transport::Manifest::Lookup::Record::Filter::EntriesByWire: entries whose primary wire is a given wire

impl super::super::LookupRecordRow {

	/// Entries whose primary wire is `Wire`, in declaration order.
	pub fn EntriesByWire(&self, Wire:Wire) -> Vec<&Entry> {
 		self.Entries.iter().filter(|Each| Each.Body.Wire == Wire).collect()
	}
}

use crate::Transport::Manifest::Entry::{Entry, Wire};

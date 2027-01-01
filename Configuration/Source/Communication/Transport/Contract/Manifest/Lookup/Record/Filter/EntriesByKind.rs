//! # Transport::Manifest::Lookup::Record::Filter::EntriesByKind: entries of one kind, in declaration order

impl super::super::LookupRecordRow {

	/// Entries of one kind, in declaration order.
	pub fn EntriesByKind(&self, Kind:Kind) -> Vec<&Entry> {
 		self.Entries.iter().filter(|Each| Each.Body.Kind == Kind).collect()
	}
}

use crate::Transport::Manifest::Entry::{Entry, Kind};

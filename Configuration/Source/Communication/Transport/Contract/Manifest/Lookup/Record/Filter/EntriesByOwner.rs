//! # Transport::Manifest::Lookup::Record::Filter::EntriesByOwner: entries owned by one plane, in declaration order

impl super::super::LookupRecordRow {

	/// Entries owned by one plane, in declaration order.
	pub fn EntriesByOwner(&self, Owner:Plane) -> Vec<&Entry> {
 		self.Entries.iter().filter(|Each| Each.Body.Owner == Owner).collect()
	}
}

use crate::Transport::Manifest::Entry::{Entry, Plane};

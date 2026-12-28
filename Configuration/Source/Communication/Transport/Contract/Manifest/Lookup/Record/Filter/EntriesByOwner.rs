//! # Transport::Manifest::Lookup::Record::Filter::EntriesByOwner: entries owned by one plane, in declaration order

impl super::super::Struct {

	/// Entries owned by one plane, in declaration order.
	pub fn EntriesByOwner(&self, Owner:Plane) -> Vec<&Entry> {
		self.Entries.iter().filter(|Each| Each.Owner == Owner).collect()
	}
}

use crate::Transport::Manifest::Entry::{Entry, Plane};

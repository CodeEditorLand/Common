//! # Transport::Manifest::Lookup::Record::Filter::EntriesByOwner: entries owned by one plane, in declaration order

use crate::Transport::Manifest::Entry::{Entry, Plane};

impl super::super::Struct {
	/// Entries owned by one plane, in declaration order.
	pub fn EntriesByOwner(&self, Owner:Plane::Enum) -> Vec<&Entry> {
		self.Entries.iter().filter(|Each| Each.Owner == Owner).collect()
	}
}

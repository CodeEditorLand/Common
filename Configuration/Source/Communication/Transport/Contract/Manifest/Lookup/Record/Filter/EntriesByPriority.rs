//! # Transport::Manifest::Lookup::Record::Filter::EntriesByPriority: entries in one scheduler lane, in declaration order

use crate::IPC::Channel::Priority;
use crate::Transport::Manifest::Entry::Entry;

impl super::super::Struct {
	/// Entries in one scheduler lane, in declaration order.
	pub fn EntriesByPriority(&self, Priority:Priority::Enum) -> Vec<&Entry> {
		self.Entries.iter().filter(|Each| Each.Priority == Priority).collect()
	}
}

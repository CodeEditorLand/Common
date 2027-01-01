//! # Transport::Manifest::Lookup::Record::Filter::EntriesByPriority: entries in one scheduler lane, in declaration order

impl super::super::LookupRecordRow {
	/// Entries in one scheduler lane, in declaration order.
	pub fn EntriesByPriority(
		&self,

		Priority: Priority::ChannelPriorityEnum,
	) -> Vec<&Entry> {
		self.Entries
			.iter()
			.filter(|Each| Each.Body.Priority == Priority)
			.collect()
	}
}

use crate::{IPC::Channel::Priority, Transport::Manifest::Entry::Entry};

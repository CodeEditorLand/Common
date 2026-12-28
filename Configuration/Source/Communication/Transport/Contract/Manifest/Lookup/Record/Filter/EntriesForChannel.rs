//! # Transport::Manifest::Lookup::Record::Filter::EntriesForChannel: entries bound to a channel id

impl super::super::Struct {

	/// Entries bound to a channel id, in declaration order.
	pub fn EntriesForChannel(&self, Channel:&str) -> Vec<&Entry> {
		self.Entries
			.iter()
			.filter(|Each| {
				Each.ChannelID.as_ref().is_some_and(|ID| ID.AsStr() == Channel)
			})
			.collect()
	}
}

use crate::Transport::Manifest::Entry::Entry;

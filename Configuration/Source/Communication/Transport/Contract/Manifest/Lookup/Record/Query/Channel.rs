//! # Transport::Manifest::Lookup::Record::Query::Channel: find a channel by its id

impl super::super::LookupRecordRow {
	/// Find a channel by its id.
	pub fn Channel(&self, ID: &str) -> Option<&Channel> {
		super::super::super::FindChannel::Fn(&self.Channels, ID)
	}
}

use crate::Transport::Manifest::Entry::Channel;

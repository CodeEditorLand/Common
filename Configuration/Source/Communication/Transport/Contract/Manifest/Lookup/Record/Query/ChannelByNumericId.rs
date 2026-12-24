//! # Transport::Manifest::Lookup::Record::Query::ChannelByNumericId: find a channel by its non-zero numeric id

use crate::Transport::Manifest::Entry::Channel;

impl super::super::Struct {
	/// Find a channel by its non-zero numeric id.
	pub fn ChannelByNumericId(&self, NumericId:u32) -> Option<&Channel> {
		if NumericId == 0 {
			return None;
		}

		self.Channels.iter().find(|Each| Each.NumericId == NumericId)
	}
}

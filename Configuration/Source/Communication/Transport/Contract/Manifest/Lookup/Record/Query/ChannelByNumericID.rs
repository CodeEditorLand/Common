//! # Transport::Manifest::Lookup::Record::Query::ChannelByNumericID: find a channel by its non-zero numeric id

impl super::super::LookupRecordRow {

	/// Find a channel by its non-zero numeric id.
	pub fn ChannelByNumericID(&self, NumericID:u32) -> Option<&Channel> {
		if NumericID == 0 {
			return None;
		}

 		self.Channels.iter().find(|Each| Each.Body.NumericID == NumericID)
	}
}

use crate::Transport::Manifest::Entry::Channel;

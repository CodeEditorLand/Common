//! # Transport::Manifest::Lookup::Record::Filter::ChannelsByWire: channels carried by a wire

impl super::super::LookupRecordRow {

	/// Channels carried by `Wire`, in declaration order.
	pub fn ChannelsByWire(&self, Wire:Wire) -> Vec<&Channel> {
 		self.Channels.iter().filter(|Each| Each.Body.Wire == Wire).collect()
	}
}

use crate::Transport::Manifest::Entry::{Channel, Wire};

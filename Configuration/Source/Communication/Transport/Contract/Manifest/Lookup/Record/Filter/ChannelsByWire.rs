//! # Transport::Manifest::Lookup::Record::Filter::ChannelsByWire: channels carried by a wire

impl super::super::Struct {

	/// Channels carried by `Wire`, in declaration order.
	pub fn ChannelsByWire(&self, Wire:Wire) -> Vec<&Channel> {
		self.Channels.iter().filter(|Each| Each.Wire == Wire).collect()
	}
}

use crate::Transport::Manifest::Entry::{Channel, Wire};

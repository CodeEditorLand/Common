//! # Transport::Manifest::Lookup::Record::Filter::ChannelForMethod: the first channel whose Methods names a method

use crate::Transport::Manifest::Entry::Channel;

impl super::super::Struct {
	/// The first channel whose `Methods` names `Method`.
	pub fn ChannelForMethod(&self, Method:&str) -> Option<&Channel> {
		self.Channels
			.iter()
			.find(|Each| Each.Methods.iter().any(|Name| Name == Method))
	}
}

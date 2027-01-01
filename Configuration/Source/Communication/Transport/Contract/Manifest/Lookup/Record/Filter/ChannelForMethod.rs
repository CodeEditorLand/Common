//! # Transport::Manifest::Lookup::Record::Filter::ChannelForMethod: the first channel whose Methods names a method

impl super::super::LookupRecordRow {

	/// The first channel whose `Methods` names `Method`.
	pub fn ChannelForMethod(&self, Method:&str) -> Option<&Channel> {
		self.Channels
			.iter()
 			.find(|Each| Each.Body.Methods.iter().any(|Name| Name == Method))
	}
}

use crate::Transport::Manifest::Entry::Channel;

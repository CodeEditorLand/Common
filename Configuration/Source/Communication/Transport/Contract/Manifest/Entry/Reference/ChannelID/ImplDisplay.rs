//! # Transport::Manifest::Entry::Reference::ChannelID::ImplDisplay: Display uses the channel name

impl fmt::Display for super::ReferenceChannelID {

	fn fmt(&self, Formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(self.AsStr())
	}
}

use std::fmt;

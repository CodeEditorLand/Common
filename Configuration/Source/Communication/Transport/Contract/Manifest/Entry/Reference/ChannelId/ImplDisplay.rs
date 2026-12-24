//! # Transport::Manifest::Entry::Reference::ChannelId::ImplDisplay: Display uses the channel name

use std::fmt;

impl fmt::Display for super::Struct {
	fn fmt(&self, Formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(self.AsStr())
	}
}

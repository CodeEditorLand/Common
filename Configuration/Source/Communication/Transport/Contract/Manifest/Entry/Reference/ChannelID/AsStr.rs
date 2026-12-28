//! # Transport::Manifest::Entry::Reference::ChannelID::AsStr: the channel name

impl super::Struct {

	/// The channel name.
	pub fn AsStr(&self) -> &str { &self.0 }
}

//! # Transport::Manifest::Entry::Reference::ChannelId::AsStr: the channel name

impl super::Struct {
	/// The channel name.
	pub fn AsStr(&self) -> &str { &self.0 }
}

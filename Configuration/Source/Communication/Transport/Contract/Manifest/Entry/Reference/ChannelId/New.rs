//! # Transport::Manifest::Entry::Reference::ChannelId::New: a channel id with the given name

impl super::Struct {
	/// A channel id with the given name.
	pub fn New(ID:impl Into<String>) -> Self { Self(ID.into()) }
}

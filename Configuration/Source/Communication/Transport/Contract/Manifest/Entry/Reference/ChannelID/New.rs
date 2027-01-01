//! # Transport::Manifest::Entry::Reference::ChannelID::New: a channel id with the given name

impl super::ReferenceChannelID {

	/// A channel id with the given name.
	pub fn New(ID:impl Into<String>) -> Self { Self(ID.into()) }
}

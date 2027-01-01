//! # Transport::Manifest::Entry::Reference::ChannelID::ImplFromStr: From<&str> wraps the name

impl From<&str> for super::ReferenceChannelID {

	fn from(ID:&str) -> Self { Self(ID.to_string()) }
}

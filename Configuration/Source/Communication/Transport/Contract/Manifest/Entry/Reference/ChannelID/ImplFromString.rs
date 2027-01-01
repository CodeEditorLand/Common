//! # Transport::Manifest::Entry::Reference::ChannelID::ImplFromString: From<String> wraps the name

impl From<String> for super::ReferenceChannelID {
	fn from(ID: String) -> Self { Self(ID) }
}

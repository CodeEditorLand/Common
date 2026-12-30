//! # Transport::Manifest::Entry::Reference::ChannelID::ImplFromString: From<String> wraps the name

impl From<String> for super::Struct {

	fn from(ID:String) -> Self { Self(ID) }
}

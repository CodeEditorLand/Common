//! # Transport::Manifest::Entry::Reference::ChannelId::ImplFromStr: From<&str> wraps the name

impl From<&str> for super::Struct {
	fn from(ID:&str) -> Self { Self(ID.to_string()) }
}

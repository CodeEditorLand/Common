//! # Transport::Manifest::Entry::Reference::ProxyRef::New: a proxy reference with the given id and interface

impl super::Struct {

	/// A proxy reference with the given id and interface.
	pub fn New(ID:impl Into<String>, Interface:impl Into<String>) -> Self {
		Self { ID:ID.into(), Interface:Interface.into() }
	}
}

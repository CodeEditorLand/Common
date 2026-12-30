//! # Transport::Manifest::Entry::Reference::EffectClaimRef::New: an effect-claim reference with the given domain and method

impl super::Struct {

	/// An effect-claim reference with the given domain and method.
	pub fn New(Domain:impl Into<String>, Method:impl Into<String>) -> Self {
		Self { Domain:Domain.into(), Method:Method.into() }
	}
}

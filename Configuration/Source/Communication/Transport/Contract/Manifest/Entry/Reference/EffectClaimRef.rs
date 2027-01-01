//! # Transport::Manifest::Entry::Reference::EffectClaimRef: a reference to one effect claim

/// A reference to one effect claim
/// (`Rest::Fact::Upstream::EffectClaims::Contract::Row::Struct` key).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceEffectClaimRef {
	/// The claim domain module name (e.g. `Configuration`).
	pub Domain: String,

	/// The claimed method or pattern.
	pub Method: String,
}

/// An effect-claim reference with the given domain and method.
mod New;

/// Validate the effect-claim reference.
mod Validate;

use serde::{Deserialize, Serialize};

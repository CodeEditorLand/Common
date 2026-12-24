//! # Transport::Manifest::Entry::Reference::EffectClaimRef::Validate: validate the effect-claim reference

use crate::Transport::Manifest::Validate::CheckIdentifier;

impl super::Struct {
	/// Validate the effect-claim reference: non-empty domain and method.
	pub fn Validate(&self) -> Result<(), String> {
		CheckIdentifier::Fn("effect claim domain", &self.Domain)?;

		CheckIdentifier::Fn("effect claim method", &self.Method)?;

		Ok(())
	}
}

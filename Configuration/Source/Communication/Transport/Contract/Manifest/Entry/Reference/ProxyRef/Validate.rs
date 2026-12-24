//! # Transport::Manifest::Entry::Reference::ProxyRef::Validate: validate the proxy reference

use crate::Transport::Manifest::Validate::CheckIdentifier;

impl super::Struct {
	/// Validate the proxy reference: non-empty id and interface.
	pub fn Validate(&self) -> Result<(), String> {
		CheckIdentifier::Fn("proxy id", &self.ID)?;

		CheckIdentifier::Fn("proxy interface", &self.Interface)?;

		Ok(())
	}
}

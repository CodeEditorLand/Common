//! # Transport::Manifest::Entry::Reference::ProxyRef::Validate: validate the proxy reference

impl super::ReferenceProxyRef {

	/// Validate the proxy reference: non-empty id and interface.
	pub fn Validate(&self) -> Result<(), String> {
		CheckIdentifier::Fn("proxy id", &self.ID)?;

		CheckIdentifier::Fn("proxy interface", &self.Interface)?;

		Ok(())
	}
}

use crate::Transport::Manifest::Validate::CheckIdentifier;

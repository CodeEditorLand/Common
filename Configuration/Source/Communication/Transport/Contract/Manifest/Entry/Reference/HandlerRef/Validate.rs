//! # Transport::Manifest::Entry::Reference::HandlerRef::Validate: validate the handler reference

impl super::ReferenceHandlerRef {

	/// Validate the handler reference: non-empty wire, module and function.
	pub fn Validate(&self) -> Result<(), String> {
		CheckIdentifier::Fn("handler wire", &self.Wire)?;

		CheckIdentifier::Fn("handler module", &self.Module)?;

		CheckIdentifier::Fn("handler function", &self.Function)?;

		Ok(())
	}
}

use crate::Transport::Manifest::Validate::CheckIdentifier;

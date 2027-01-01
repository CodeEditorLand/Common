//! # Transport::Manifest::Entry::Policy::Cancellation::Validate: validate the cancellation policy

impl super::PolicyCancellationRow {

	/// Validate the cancellation policy: a supported row names its cancel
	/// method; an unsupported row carries no method.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Supported {
			CheckIdentifier::Fn("cancellation method", &self.Method)?;
		} else if !self.Method.is_empty() {
			return Err(
				"cancellation is not supported but names a Method".to_string()
			);
		}

		Ok(())
	}
}

use crate::Transport::Manifest::Validate::CheckIdentifier;

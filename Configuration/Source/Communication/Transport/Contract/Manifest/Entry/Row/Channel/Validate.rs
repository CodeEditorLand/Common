//! # Transport::Manifest::Entry::Row::Channel::Validate: validate this channel row's own fields

impl super::RowChannelRow {

	/// Validate this channel row's own fields.
	///
	/// # Errors
	///
	/// Returns a message naming the offending field or row when the row is
	/// malformed; see the `Validate` module contract for the complete rule
	/// list.
	pub fn Validate(&self) -> Result<(), String> {
		CheckIdentifier::Fn("channel id", self.ID.AsStr())?;

		if self.Wire == Wire::None {
			return Err(format!("channel {}: Wire cannot be None", self.ID));
		}

		if let Some(Proxy) = &self.Proxy {
			Proxy.Validate()?;
		}

		if let Some(Handler) = &self.Handler {
			Handler.Validate()?;
		}

		self.Cancellation.Validate()?;

		self.Backpressure.Validate()?;

		self.Reconnect.Validate()?;

		self.ValidateMethodsAndEvents()?;

		Ok(())
	}
}

use crate::Transport::Manifest::Validate::CheckIdentifier;

use super::super::super::Vocabulary::Wire::VocabularyWire as Wire;

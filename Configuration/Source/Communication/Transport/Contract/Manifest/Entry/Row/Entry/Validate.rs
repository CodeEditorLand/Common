//! # Transport::Manifest::Entry::Row::Entry::Validate: validate this manifest row's own fields

impl super::RowEntryRow {

	/// Validate this manifest row's own fields.
	///
	/// # Errors
	///
	/// Returns a message naming the offending field or row when the row is
	/// malformed; see the `Validate` module contract for the complete rule
	/// list.
	pub fn Validate(&self) -> Result<(), String> {
		CheckIdentifier::Fn("entry id", &self.ID)?;

		self.Shape.Validate()?;

		self.Handler.Validate()?;

		if let Some(Proxy) = &self.Proxy {
			Proxy.Validate()?;
		}

		if let Some(Claim) = &self.EffectClaim {
			Claim.Validate()?;
		}

		if let Some(ChannelID) = &self.ChannelID {
			CheckIdentifier::Fn("channel id", ChannelID.AsStr())?;
		}

		self.Cancellation.Validate()?;

		self.ValidateTransports()?;

		self.ValidateDirection()?;

		Ok(())
	}
}

use crate::Transport::Manifest::Validate::CheckIdentifier;

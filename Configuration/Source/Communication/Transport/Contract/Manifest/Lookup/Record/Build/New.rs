//! # Transport::Manifest::Lookup::Record::Build::New: build a catalog after validating every row, id and channel reference

impl super::super::LookupRecordRow {
	/// Build a catalog after validating every row, id and channel reference.
	///
	/// # Errors
	///
	/// Returns the first `Validate::Manifest` refusal.
	pub fn New(
		Entries: Vec<Entry>,

		Channels: Vec<Channel>,
	) -> Result<Self, String> {
		crate::Transport::Manifest::Validate::Manifest::Fn(
			&Entries, &Channels,
		)?;

		Ok(Self { Entries, Channels })
	}
}

use crate::Transport::Manifest::Entry::{Channel, Entry};

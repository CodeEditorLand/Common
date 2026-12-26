//! # Transport::Manifest::Validate::Manifest: validate the complete manifest

/// Validate the complete manifest: every entry and channel row, unique ids,
/// and every entry `ChannelID` resolving to a channel row.
pub fn Fn(Entries:&[Entry], Channels:&[Channel]) -> Result<(), String> {

	super::Entries::Fn(Entries)?;

	super::Channels::Fn(Channels)?;

	let Known:HashSet<&str> =
		Channels.iter().map(|Each| Each.ID.AsStr()).collect();

	for Entry in Entries {
		if let Some(ChannelID) = &Entry.ChannelID {
			if !Known.contains(ChannelID.AsStr()) {
				return Err(format!(
					"entry {}: ChannelId {} does not resolve to a Channel",

					Entry.ID, ChannelID
				));
			}
		}
	}

	Ok(())
}

use std::collections::HashSet;

use crate::Transport::Manifest::Entry::{Channel, Entry};

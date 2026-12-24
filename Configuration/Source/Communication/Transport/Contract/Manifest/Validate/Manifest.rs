//! # Transport::Manifest::Validate::Manifest: validate the complete manifest

use std::collections::HashSet;

use crate::Transport::Manifest::Entry::{Channel, Entry};

/// Validate the complete manifest: every entry and channel row, unique ids,
/// and every entry `ChannelId` resolving to a channel row.
pub fn Fn(Entries:&[Entry], Channels:&[Channel]) -> Result<(), String> {
	super::Entries::Fn(Entries)?;

	super::Channels::Fn(Channels)?;

	let Known:HashSet<&str> =
		Channels.iter().map(|Each| Each.ID.AsStr()).collect();

	for Entry in Entries {
		if let Some(ChannelId) = &Entry.ChannelId {
			if !Known.contains(ChannelId.AsStr()) {
				return Err(format!(
					"entry {}: ChannelId {} does not resolve to a Channel",
					Entry.ID, ChannelId
				));
			}
		}
	}

	Ok(())
}

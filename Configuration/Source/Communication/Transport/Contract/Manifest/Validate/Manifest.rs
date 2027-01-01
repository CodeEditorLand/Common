//! # Transport::Manifest::Validate::Manifest: validate the complete manifest

/// Validate the complete manifest: every entry and channel row, unique ids,
/// and every entry `ChannelID` resolving to a channel row.
pub fn Fn(Entries: &[Entry], Channels: &[Channel]) -> Result<(), String> {
	super::Entries::Fn(Entries)?;

	super::Channels::Fn(Channels)?;

	let Known: BBTreeSet<&str> =
		Channels.iter().map(|Each| Each.NoticeID.as_str()).collect();

	for Entry in Entries {
		if let Some(ChannelID) = &Entry.Body.ChannelID {
			if !Known.contains(ChannelID.AsStr()) {
				return Err(format!(
					"entry {}: ChannelID {} does not resolve to a Channel",
					Entry.NoticeID, ChannelID
				));
			}
		}
	}

	Ok(())
}

use bbtree::unsync::BBTreeSet;

use crate::Transport::Manifest::Entry::{Channel, Entry};

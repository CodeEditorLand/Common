//! # Transport::Manifest::Lookup::FindChannel: find a channel by id in a slice of channels

/// Find a channel by id in a slice of channels.
pub fn Fn<'A>(Channels:&'A [Channel], ID:&str) -> Option<&'A Channel> {

	Channels.iter().find(|Each| Each.ID.AsStr() == ID)
}

use super::super::Entry::Channel;

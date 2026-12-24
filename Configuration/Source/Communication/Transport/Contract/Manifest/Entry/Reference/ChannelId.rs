//! # Transport::Manifest::Entry::Reference::ChannelId: a channel identifier

use serde::{Deserialize, Serialize};

/// A channel identifier: the channel name a `Channel` row is keyed by.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Struct(pub String);

/// A channel id with the given name.
mod New;

/// The channel name.
mod AsStr;

/// `Display` uses the channel name.
mod ImplDisplay;

/// `From<String>` wraps the name.
mod ImplFromString;

/// `From<&str>` wraps the name.
mod ImplFromStr;

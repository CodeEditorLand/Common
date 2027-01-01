//! # Transport::Manifest::Entry::Vocabulary::Kind: what a manifest row describes

/// What a manifest row describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VocabularyKindEnum {

	/// A client-to-host request expecting one response.
	Request,

	/// A client-to-host fire-and-forget notification.
	Notification,

	/// A host-to-client event.
	Event,

	/// A method call on a transport channel.
	ChannelCall,

	/// An event delivered on a transport channel.
	ChannelEvent,
}

use serde::{Deserialize, Serialize};

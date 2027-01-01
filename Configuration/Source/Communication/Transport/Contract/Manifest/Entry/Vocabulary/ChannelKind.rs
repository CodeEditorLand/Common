//! # Transport::Manifest::Entry::Vocabulary::ChannelKind: what kind of channel a Channel row describes

/// What kind of channel a `Channel` row describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VocabularyChannelKindEnum {

	/// Methods only (`Methods` non-empty, `Events` empty).
	Call,

	/// Events only (`Events` non-empty, `Methods` empty).
	Event,

	/// Both methods and events.
	Duplex,
}

use serde::{Deserialize, Serialize};

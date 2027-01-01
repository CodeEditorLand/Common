//! # Transport::Manifest::Entry::Vocabulary::BackpressureMode: how a channel handles a slow consumer

/// How a channel handles a slow consumer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VocabularyBackpressureMode {

	/// No buffering; the producer waits or refuses.
	None,

	/// Buffer up to `Capacity` messages.
	Bounded,

	/// Drop the oldest buffered message when full.
	DropOldest,

	/// Drop the newest message when full.
	DropNewest,
}

use serde::{Deserialize, Serialize};

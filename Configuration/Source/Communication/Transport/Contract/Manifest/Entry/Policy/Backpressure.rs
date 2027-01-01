//! # Transport::Manifest::Entry::Policy::Backpressure: a channel's backpressure policy

/// A channel's backpressure policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyBackpressureRow {
	/// The policy mode.
	pub Mode: BackpressureMode::VocabularyBackpressureMode,

	/// The buffer capacity; zero only when `Mode` is `None`.
	pub Capacity: u32,
}

/// No backpressure policy.
mod None;

/// `Default` is no backpressure policy.
mod ImplDefault;

/// Validate the backpressure policy.
mod Validate;

use serde::{Deserialize, Serialize};

use super::super::Vocabulary::BackpressureMode;

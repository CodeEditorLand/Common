//! # Transport::Manifest::Entry::Policy::Cancellation: whether a row can be cancelled, and the method that cancels it

/// Whether a row can be cancelled, and the method that cancels it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyCancellationRow {
	/// Whether cancellation is supported.
	pub Supported: bool,

	/// The cancel method/wire, empty when unsupported.
	pub Method: String,
}

/// No cancellation.
mod None;

/// Cancellation through `Method`.
mod Operation;

/// `Default` is no cancellation.
mod ImplDefault;

/// Validate the cancellation policy.
mod Validate;

use serde::{Deserialize, Serialize};

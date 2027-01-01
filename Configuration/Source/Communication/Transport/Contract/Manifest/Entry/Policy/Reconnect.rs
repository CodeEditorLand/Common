//! # Transport::Manifest::Entry::Policy::Reconnect: a channel's reconnect policy

/// A channel's reconnect policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyReconnect {
	/// Whether the channel reconnects after a drop.
	pub Enabled: bool,

	/// Maximum reconnect attempts; zero when disabled.
	pub MaxAttempts: u32,

	/// Delay between attempts in milliseconds; zero when disabled.
	pub DelayMilliseconds: u64,
}

/// No reconnect policy.
mod None;

/// `Default` is no reconnect policy.
mod ImplDefault;

/// Validate the reconnect policy.
mod Validate;

use serde::{Deserialize, Serialize};

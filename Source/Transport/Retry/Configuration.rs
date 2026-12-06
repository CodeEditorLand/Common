//! # Transport::Retry::Configuration: retry timings
//!
//! Exports: `Struct`.

use std::time::Duration;

/// Configuration for retry behaviour.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Maximum number of retry attempts.
	pub MaximumAttempts:u32,

	/// Base delay for exponential backoff.
	pub BaseDelay:Duration,

	/// Maximum delay cap.
	pub MaximumDelay:Duration,

	/// Whether to add jitter to retry delays.
	pub JitterEnabled:bool,
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			MaximumAttempts:3,

			BaseDelay:Duration::from_millis(100),

			MaximumDelay:Duration::from_secs(10),

			JitterEnabled:true,
		}
	}
}

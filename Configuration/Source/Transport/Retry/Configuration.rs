//! # Transport::Retry::Configuration: retry timings
//!
//! ## What this is
//!
//! The retry policy view: maximum attempts (default 3), base delay (100 ms),
//! maximum delay (10 s) and jitter (default on), projected from the shared
//! `Transport::Config` via `From` with standalone defaults as fallback.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain config struct; the retry strategy
//!   owns enforcement.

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

/// Project the shared transport configuration onto the retry view.
///
/// `Transport::Config` is the one place the numbers are declared; this type is
/// the retry strategy's view of them. The defaults above remain the standalone
/// fallback, so a caller that has no `Config` still gets a usable policy.
impl From<&super::super::Config::Struct> for Struct {
	fn from(Config:&super::super::Config::Struct) -> Self {
		Self {
			MaximumAttempts:Config.MaximumRetries,

			BaseDelay:Config.RetryBaseDelay,

			MaximumDelay:Config.RetryMaximumDelay,

			JitterEnabled:Config.RetryJitterEnabled,
		}
	}
}

#[cfg(test)]
mod Test {

	use std::time::Duration;

	use super::Struct;
	use crate::Transport::Config;

	/// The shared configuration is the authority; this view must not restate a
	/// different number.
	#[test]
	fn ProjectsTheSharedConfiguration() {
		let Shared = Config::Struct::default()
			.WithMaximumRetries(7)
			.WithRetryBaseDelay(Duration::from_millis(250))
			.WithRetryMaximumDelay(Duration::from_secs(4))
			.WithRetryJitter(false);

		let View = Struct::from(&Shared);

		assert_eq!(View.MaximumAttempts, 7);

		assert_eq!(View.BaseDelay, Duration::from_millis(250));

		assert_eq!(View.MaximumDelay, Duration::from_secs(4));

		assert!(!View.JitterEnabled);
	}

	#[test]
	fn DefaultsAgreeWithTheSharedDefaults() {
		let Shared = Config::Struct::default();

		let View = Struct::from(&Shared);

		let Fallback = Struct::default();

		assert_eq!(View.MaximumAttempts, Fallback.MaximumAttempts);

		assert_eq!(View.BaseDelay, Fallback.BaseDelay);

		assert_eq!(View.MaximumDelay, Fallback.MaximumDelay);

		assert_eq!(View.JitterEnabled, Fallback.JitterEnabled);
	}
}

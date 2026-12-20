//! # Transport::Retry::Configuration: retry timings
//!
//! ## Contract
//!
//! - `Struct` carries `MaximumAttempts`, `BaseDelay`, `MaximumDelay` and
//!   `JitterEnabled`.
//! - `Default` yields 3 attempts, 100 ms base delay, 10 s maximum delay and
//!   jitter enabled.
//! - `From<&Transport::Config::Struct>` projects `MaximumRetries`,
//!   `RetryBaseDelay`, `RetryMaximumDelay` and `RetryJitterEnabled` from the
//!   shared configuration; the shared configuration is the authority.
//! - `Validate() -> Result<(), String>`: refuses zero `MaximumAttempts`, a zero
//!   `BaseDelay` or `MaximumDelay`, and a `MaximumDelay` below `BaseDelay`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `Validate` checks only the numeric bounds; the retry strategy owns how
//!   delays are scheduled and enforced.
//! - Nothing at this level beyond that: it is a plain config struct.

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

impl Struct {

	/// Validates the retry timings.
	///
	/// # Errors
	///
	/// Returns a message when `MaximumAttempts` is zero, `BaseDelay` or
	/// `MaximumDelay` is zero, or `MaximumDelay` is below `BaseDelay`.
	pub fn Validate(&self) -> Result<(), String> {
		if self.MaximumAttempts == 0 {
			return Err(
				"maximum_attempts must be greater than zero".to_string()
			);
		}

		if self.BaseDelay.is_zero() {
			return Err("base_delay must be greater than zero".to_string());
		}

		if self.MaximumDelay.is_zero() {
			return Err("maximum_delay must be greater than zero".to_string());
		}

		if self.MaximumDelay < self.BaseDelay {
			return Err(format!(
				"maximum_delay ({:?}) is below base_delay ({:?})",

				self.MaximumDelay, self.BaseDelay
			));
		}

		Ok(())
	}
}

impl Default for Struct {

	fn default() -> Self {
		Self {
			BaseDelay:Duration::from_millis(100),

			JitterEnabled:true,

			MaximumAttempts:3,

			MaximumDelay:Duration::from_secs(10),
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
			BaseDelay:Config.RetryBaseDelay,

			JitterEnabled:Config.RetryJitterEnabled,

			MaximumAttempts:Config.MaximumRetries,

			MaximumDelay:Config.RetryMaximumDelay,
		}
	}
}

#[cfg(test)]
mod Test {
	//! # Transport::Retry::Configuration::Test: projection and defaults
	//!
	//! ## Contract
	//!
	//! - Proves `From<&Config::Struct>` projects every field and `Default`
	//!   agrees with the shared configuration's defaults; `Validate` accepts
	//!   the defaults and refuses zero attempts, zero delays and a maximum
	//!   below the base delay.
	//!
	//! ## Limits
	//!
	//! - Test-only; it asserts no retry scheduling.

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

	/// `Validate` accepts the defaults and refuses zero attempts, zero delays
	/// and a maximum delay below the base delay.
	#[test]
	fn InvalidTimingsAreRefused() {
		assert!(Struct::default().Validate().is_ok());

		let NoAttempts = Struct { MaximumAttempts:0, ..Struct::default() };

		assert!(NoAttempts.Validate().is_err());

		let ZeroBase = Struct { BaseDelay:Duration::ZERO, ..Struct::default() };

		assert!(ZeroBase.Validate().is_err());

		let ZeroMaximum =
			Struct { MaximumDelay:Duration::ZERO, ..Struct::default() };

		assert!(ZeroMaximum.Validate().is_err());

		let Inverted = Struct {
			BaseDelay:Duration::from_secs(5),

			MaximumDelay:Duration::from_secs(1),
			..Struct::default()
		};

		assert!(Inverted.Validate().is_err());
	}
}

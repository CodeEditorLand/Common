//! # Transport::Retry::Configuration: retry timings
//!
//! ## Contract
//!
//! - `RetryConfigurationRow` carries `MaximumAttempts`, `BaseDelay`,
//!   `MaximumDelay` and `JitterEnabled`.
//! - `Default` yields 3 attempts, 100 ms base delay, 10 s maximum delay and
//!   jitter enabled.
//! - `From<&Transport::Config::MessageConfiguration>` projects
//!   `MaximumRetries`, `RetryBaseDelay`, `RetryMaximumDelay` and
//!   `RetryJitterEnabled` from the shared configuration; the shared
//!   configuration is the authority.
//! - `Validate() -> Result<(), String>`: refuses zero `MaximumAttempts`, a zero
//!   `BaseDelay` or `MaximumDelay`, and a `MaximumDelay` below `BaseDelay`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `Validate` checks only the numeric bounds; the retry strategy owns how
//!   delays are scheduled and enforced.
//! - Nothing at this level beyond that: it is a plain config struct.

/// Configuration for retry behaviour.
#[derive(Debug, Clone)]
pub struct RetryConfigurationRow {
	/// Maximum number of retry attempts.
	pub MaximumAttempts: u32,

	/// Base delay for exponential backoff.
	pub BaseDelay: Duration,

	/// Maximum delay cap.
	pub MaximumDelay: Duration,

	/// Whether to add jitter to retry delays.
	pub JitterEnabled: bool,
}

/// `Default` yields 3 attempts, 100 ms base delay, 10 s maximum delay and
/// jitter enabled.
mod ImplDefault;

/// Project the shared transport configuration onto the retry view.
mod ImplFromConfigStructRef;

/// Validate the retry timings.
mod Validate;

/// Projection and defaults tests.
#[cfg(test)]
mod Test;

use std::time::Duration;

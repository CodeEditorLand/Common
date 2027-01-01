//! # Transport::Retry: the retry strategy
//!
//! ## Contract
//!
//! - `ContractRetry` selects a retry policy: `None`, `Fixed`, `Exponential` or
//!   `ExponentialJitter`.
//! - Declares `Configuration` (timings) and `Decision` (replay verdict).
//!
//! ## Limits
//!
//! - Nothing at this level: it is an enum and a declaration; `Retry::Decision`
//!   owns whether a failure may be replayed and `Retry::Configuration` owns the
//!   timings.

/// Retry strategy selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContractRetry {

	/// No retries.
	None,

	/// Fixed delay between retries.
	Fixed,

	/// Exponential backoff.
	Exponential,

	/// Exponential backoff with jitter.
	ExponentialJitter,
}

/// The retry timings this strategy is applied with.
pub mod Configuration;

/// Whether one failure may be replayed, given its effect and commit state.
pub mod Decision;

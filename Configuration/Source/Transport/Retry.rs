//! # Transport::Retry: the retry strategy
//!
//! Exports: `Enum`.

/// Retry strategy selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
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

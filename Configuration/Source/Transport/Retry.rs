//! # Transport::Retry: the retry strategy
//!
//! ## What this is
//!
//! The retry strategy selector (`None`, `Fixed`, `Exponential`,
//! `ExponentialJitter`) with its `Configuration` and `Decision` children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is an enum and a declaration; `Retry::Decision`
//!   owns whether a failure may be replayed.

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

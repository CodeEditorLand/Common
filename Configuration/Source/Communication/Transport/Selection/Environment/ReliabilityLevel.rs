//! # Transport::Environment::ReliabilityLevel: the reliability requirement
//!
//! ## Contract
//!
//! - `EnvironmentReliabilityLevel` orders the reliability requirement: `Low =
//!   1`, `Medium = 2`, `High = 3`, `Critical = 4` (derived `Ord` follows the
//!   discriminants).
//!
//! ## Limits
//!
//! - Does not measure or enforce transport reliability; the selection strategy
//!   owns enforcement.

/// Reliability requirement level, ordered `Low` through `Critical`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EnvironmentReliabilityLevel {
	/// Low reliability requirement.
	Low = 1,

	/// Medium reliability requirement.
	Medium = 2,

	/// High reliability requirement.
	High = 3,

	/// Critical reliability requirement.
	Critical = 4,
}

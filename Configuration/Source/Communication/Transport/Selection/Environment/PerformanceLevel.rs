//! # Transport::Environment::PerformanceLevel: the performance requirement
//!
//! ## Contract
//!
//! - `EnvironmentPerformanceLevel` orders the performance requirement: `Low =
//!   1`, `Medium = 2`, `High = 3`, `Critical = 4` (derived `Ord` follows the
//!   discriminants).
//!
//! ## Limits
//!
//! - Does not compare a transport's measured performance against the level; the
//!   selection strategy owns enforcement.

/// Performance requirement level, ordered `Low` through `Critical`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EnvironmentPerformanceLevel {
	/// Low performance requirement.
	Low = 1,

	/// Medium performance requirement.
	Medium = 2,

	/// High performance requirement.
	High = 3,

	/// Critical performance requirement.
	Critical = 4,
}

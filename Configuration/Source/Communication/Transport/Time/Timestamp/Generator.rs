//! # Transport::Timestamp::Generator: how a timestamp is read
//!
//! ## Contract
//!
//! - `Trait::Now() -> Type` returns the current timestamp in microseconds since
//!   the Unix epoch.
//!
//! ## Limits
//!
//! - The method is infallible, so a backend with no readable clock must still
//!   return a value (for example `0`) rather than report an error.

/// Generator trait for timestamps.
pub trait TimestampGeneratorTrait {

	/// Returns the current timestamp in microseconds since the Unix epoch.
	fn Now() -> super::TimeTimestamp;
}

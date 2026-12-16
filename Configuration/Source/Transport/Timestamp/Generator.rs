//! # Transport::Timestamp::Generator: how a timestamp is read
//!
//! Exports: `Trait`.

/// Generator trait for timestamps.
pub trait Trait {
	/// Returns the current timestamp in microseconds since the Unix epoch.
	fn Now() -> super::Type;
}

//! # Transport::Timestamp::Generator: how a timestamp is read
//!
//! ## What this is
//!
//! The trait a transport backend implements to read the current timestamp in
//! microseconds since the Unix epoch.
//!
//! ## What it refuses
//!
//! - Nothing at this level: the trait has one infallible method; a backend that
//!   cannot read a clock cannot satisfy it.

/// Generator trait for timestamps.
pub trait Trait {
	/// Returns the current timestamp in microseconds since the Unix epoch.
	fn Now() -> super::Type;
}

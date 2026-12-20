//! # Transport::Timestamp::System: the system-clock generator
//!
//! ## Contract
//!
//! - `Struct::Now() -> Type` reads `SystemTime::now()` and converts it to
//!   microseconds since the Unix epoch.
//! - Refuses a pre-epoch clock error by returning `0` (mechanism:
//!   `unwrap_or(0)`).
//!
//! ## Limits
//!
//! - Follows the wall clock, so values are not guaranteed monotonic.
//! - Resolution is one microsecond; a value beyond `u64` microseconds would
//!   truncate in the cast.

use std::time::{SystemTime, UNIX_EPOCH};

use super::Generator;

/// Default timestamp generator using the system clock.
pub struct Struct;

impl Generator::Trait for Struct {

	fn Now() -> super::Type {
		SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.map(|Duration| Duration.as_micros() as super::Type)
			.unwrap_or(0)
	}
}

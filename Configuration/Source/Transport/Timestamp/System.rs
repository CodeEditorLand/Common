//! # Transport::Timestamp::System: the system-clock generator
//!
//! ## What this is
//!
//! The default `Generator::Trait` implementation: reads `SystemTime::now()`
//! and converts it to microseconds since the Unix epoch.
//!
//! ## What it refuses
//!
//! - A pre-epoch clock: `unwrap_or(0)` yields `0` instead of panicking.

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

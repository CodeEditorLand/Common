//! # Transport::Timestamp::System: the system-clock generator
//!
//! Reads `SystemTime::now()` and converts it to microseconds.
//!
//! Exports: `Struct`.

use std::time::{SystemTime, UNIX_EPOCH};

use super::Generator;

/// Default timestamp generator using the system clock.
pub struct Struct;

impl Generator::Trait for Struct {
	fn Now() -> super::super::Type {
		SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.map(|Duration| Duration.as_micros() as super::super::Type)
			.unwrap_or(0)
	}
}

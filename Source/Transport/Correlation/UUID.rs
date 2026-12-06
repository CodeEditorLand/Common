//! # Transport::Correlation::UUID: the default generator
//!
//! Mints a UUID v4 per call.
//!
//! Exports: `Struct`.

use super::Generator;

/// Default correlation ID generator using UUID v4.
pub struct Struct;

impl Generator::Trait for Struct {
	fn Generate() -> super::super::Type { uuid::Uuid::new_v4().to_string() }
}

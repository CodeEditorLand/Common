//! # Transport::Correlation::UUID: the default generator
//!
//! ## What this is
//!
//! The default `Generator::Trait` implementation: mints a fresh UUID v4 per
//! call.
//!
//! ## What it refuses
//!
//! - Nothing: `Generate` is infallible and always returns a new string.

use super::Generator;

/// Default correlation ID generator using UUID v4.
pub struct Struct;

impl Generator::Trait for Struct {
	fn Generate() -> super::Type { uuid::Uuid::new_v4().to_string() }
}

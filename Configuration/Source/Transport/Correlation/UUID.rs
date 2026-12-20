//! # Transport::Correlation::UUID: the default generator
//!
//! ## Contract
//!
//! - `Struct` implements `Generator::Trait`; `Generate() -> Type` mints a fresh
//!   UUID v4 string per call (mechanism: `uuid::Uuid::new_v4().to_string()`).
//!
//! ## Limits
//!
//! - `Generate` is infallible and does not check for collisions; uniqueness is
//!   probabilistic.

use super::Generator;

/// Default correlation ID generator using UUID v4.
pub struct Struct;

impl Generator::Trait for Struct {

	fn Generate() -> super::Type { uuid::Uuid::new_v4().to_string() }
}

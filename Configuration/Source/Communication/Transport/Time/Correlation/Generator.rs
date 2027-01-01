//! # Transport::Correlation::Generator: how a correlation ID is minted
//!
//! ## Contract
//!
//! - `Trait::Generate() -> Type`: mints a new unique correlation ID.
//!
//! ## Limits
//!
//! - Does not provide an error path: `Generate` is infallible, so an
//!   implementation that cannot mint an ID cannot satisfy the trait.

/// Generator trait for correlation IDs.
pub trait CorrelationGenerator {

	/// Generates a new unique correlation ID.
	fn Generate() -> super::TimeCorrelationType;
}

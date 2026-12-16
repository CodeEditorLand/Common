//! # Transport::Correlation::Generator: how a correlation ID is minted
//!
//! Exports: `Trait`.

/// Generator trait for correlation IDs.
pub trait Trait {
	/// Generates a new unique correlation ID.
	fn Generate() -> super::Type;
}

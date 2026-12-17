//! # Transport::Correlation::Generator: how a correlation ID is minted
//!
//! ## What this is
//!
//! The trait a transport backend implements to mint a new unique correlation
//! ID.
//!
//! ## What it refuses
//!
//! - Nothing at this level: the trait has one infallible method; an
//!   implementation that cannot mint an ID cannot satisfy it.

/// Generator trait for correlation IDs.
pub trait Trait {
	/// Generates a new unique correlation ID.
	fn Generate() -> super::Type;
}

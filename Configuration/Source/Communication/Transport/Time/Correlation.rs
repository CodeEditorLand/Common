//! # Transport::Correlation: the request-correlation identifier
//!
//! ## Contract
//!
//! - `Type` is `String`, the correlation ID used to match responses to
//!   requests.
//! - `Generator::Trait` implementations mint a new unique `Type`.
//!
//! ## Limits
//!
//! - Nothing at this level: type alias and module declarations; the
//!   `Generator::Trait` implementations own minting.

/// A correlation ID.
pub type TimeCorrelationType = String;

/// The generator contract.
pub mod Generator;

/// The UUID-v4 generator.
pub mod UUID;

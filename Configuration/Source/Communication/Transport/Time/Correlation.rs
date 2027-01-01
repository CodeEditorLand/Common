//! # Transport::Correlation: the request-correlation identifier
//!
//! ## Contract
//!
//! - `TimeCorrelationType` is `String`, the correlation ID used to match
//!   responses to requests.
//! - `Generator::CorrelationGenerator` implementations mint a new unique
//!   `TimeCorrelationType`.
//!
//! ## Limits
//!
//! - Nothing at this level: type alias and module declarations; the
//!   `Generator::CorrelationGenerator` implementations own minting.

/// A correlation ID.
pub type TimeCorrelationType = String;

/// The generator contract.
pub mod Generator;

/// The UUID-v4 generator.
pub mod UUID;

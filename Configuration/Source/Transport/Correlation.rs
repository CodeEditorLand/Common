//! # Transport::Correlation: the request-correlation identifier
//!
//! Used to uniquely identify requests and match responses to requests.
//!
//! Exports: `Type`.

/// A correlation ID.
pub type Type = String;

/// The generator contract.
pub mod Generator;

/// The UUID-v4 generator.
pub mod UUID;

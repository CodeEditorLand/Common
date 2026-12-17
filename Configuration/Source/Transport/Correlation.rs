//! # Transport::Correlation: the request-correlation identifier
//!
//! ## What this is
//!
//! The request-correlation identifier type (`String`) used to match responses
//! to requests, together with its `Generator` contract and `UUID` child.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a type alias and a declaration; the
//!   `Generator::Trait` implementations own minting.

/// A correlation ID.
pub type Type = String;

/// The generator contract.
pub mod Generator;

/// The UUID-v4 generator.
pub mod UUID;

//! # Transport::Timestamp: the transport clock
//!
//! Time in microseconds since the Unix epoch (1970-01-01 00:00:00 UTC).
//!
//! Exports: `Type`.

/// A timestamp in microseconds since the Unix epoch.
pub type Type = u64;

/// The generator contract.
pub mod Generator;

/// The system-clock generator.
pub mod System;

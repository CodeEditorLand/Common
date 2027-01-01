//! # Transport::Timestamp: the transport clock
//!
//! ## Contract
//!
//! - `TimeTimestamp` is a `u64` timestamp in microseconds since the Unix epoch.
//! - Declares `Generator` (the clock contract) and `System` (the system-clock
//!   implementation).
//!
//! ## Limits
//!
//! - Nothing at this level: it is a type alias and a declaration; the
//!   `Generator::TimestampGeneratorTrait` implementations own reading the
//!   clock.
//! - No monotonicity or epoch-overflow guarantee is attached to
//!   `TimeTimestamp`.

/// A timestamp in microseconds since the Unix epoch.
pub type TimeTimestamp = u64;

/// The generator contract.
pub mod Generator;

/// The system-clock generator.
pub mod System;

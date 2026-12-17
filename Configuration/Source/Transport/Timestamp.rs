//! # Transport::Timestamp: the transport clock
//!
//! ## What this is
//!
//! The transport timestamp type: microseconds since the Unix epoch, with its
//! `Generator` contract and `System` child.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a type alias and a declaration; the
//!   `Generator::Trait` implementations own reading the clock.

/// A timestamp in microseconds since the Unix epoch.
pub type Type = u64;

/// The generator contract.
pub mod Generator;

/// The system-clock generator.
pub mod System;

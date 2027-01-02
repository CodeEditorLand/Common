//! # Telemetry::Schema::Provenance: the FNV-1a provenance digest over the authored rows
//!
//! ## Contract
//!
//! - `Digest::Fn() -> String`: FNV-1a 64-bit provenance digest over the
//!   canonical row text of the event and mark tables.
//! - `Feed`: private FNV-1a feed helper with a field separator.
//!
//! ## Limits
//!
//! - Pure `std`: no I/O, no clock, no serialization crate.

/// FNV-1a 64-bit provenance digest over the canonical row text
#[path = "Provenance/Digest.rs"]
pub mod Digest;

/// private FNV-1a feed helper
#[path = "Provenance/Feed.rs"]
mod Feed;

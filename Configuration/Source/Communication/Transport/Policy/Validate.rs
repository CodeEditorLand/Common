//! # Transport::Policy::Validate: validate the authored policy tables and projected channel wires
//!
//! ## Contract
//!
//! - `Table::Fn`: refuses an empty schema, version or owner; a missing or
//!   out-of-order carrier row; an inconsistent capacity; an empty or repeated
//!   envelope field role; an empty or repeated coalescing channel; a
//!   non-positive limit; and an inconsistent gRPC frame header layout.
//! - `Wire::Fn`: refuses an empty or repeated projected channel wire.
//!
//! ## Limits
//!
//! - Pure validation; returns the first refusal as `String`.

/// validate the authored policy tables
#[path = "Validate/Table.rs"]
pub mod Table;

/// validate the projected channel wire list
#[path = "Validate/Wire.rs"]
pub mod Wire;

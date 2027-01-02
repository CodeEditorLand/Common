//! # Telemetry::Schema::Row: the authored property and event row shapes and event table
//!
//! ## Contract
//!
//! - `Property::Struct` is one typed property of an event: key, value type,
//!   required flag, privacy class, OTel attribute and 1DS key.
//! - `Event::Struct` is one authored telemetry event row: wire id, generated
//!   variant, kind, severity, privacy, OTel and 1DS names, error suffix and
//!   typed properties; `Event::Table::Const` holds the closed first-party event
//!   table.
//!
//! ## Limits
//!
//! - Row declarations and authored table data only; validation lives in
//!   `Validate`, lookup in `Lookup`.

/// one typed property of an event
#[path = "Row/Property.rs"]
pub mod Property;

/// one authored telemetry event row and its table
#[path = "Row/Event.rs"]
pub mod Event;

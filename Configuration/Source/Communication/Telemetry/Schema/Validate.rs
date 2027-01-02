//! # Telemetry::Schema::Validate: validation of the authored schema and event property sets
//!
//! ## Contract
//!
//! - `Table::Fn() -> Result<(), &'static str>`: validates the authored schema and
//!   returns the first refusal.
//! - `Properties::Fn(Declared, Properties) -> Result<(), Refusal>`: validates a
//!   property set against one declared property table.
//! - `Event::Fn(ID, Properties) -> Result<(), Refusal>`: validates one wire event
//!   id and its property set against the schema.
//!
//! ## Limits
//!
//! - Pure validation; no I/O and no mutation of the authored rows.

/// validate the authored schema table
#[path = "Validate/Table.rs"]
pub mod Table;

/// validate a property set against a declared property table
#[path = "Validate/Properties.rs"]
pub mod Properties;

/// validate one event id and its property set
#[path = "Validate/Event.rs"]
pub mod Event;

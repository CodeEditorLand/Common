//! # Telemetry::Schema::Lookup: exact and templated event and mark id lookup
//!
//! ## Contract
//!
//! - `Event::Fn(ID) -> Option<&'static Event>`: resolves one exact or templated
//!   event id to its authored row; unknown ids return `None`.
//! - `Mark::Fn(ID) -> Option<&'static str>`: resolves a browser mark id to its
//!   closed mark row.
//! - `IsCommand`: private wire-command suffix validation helper.
//!
//! ## Limits
//!
//! - Pure lookup; no I/O and no mutation.

/// resolve one exact or templated event id
#[path = "Lookup/Event.rs"]
pub mod Event;

/// resolve a browser mark id to its synthetic row
#[path = "Lookup/Mark.rs"]
pub mod Mark;

/// private wire-command validation helper
#[path = "Lookup/IsCommand.rs"]
mod IsCommand;

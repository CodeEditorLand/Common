//! # Telemetry::Schema::Name: generated variant and OTel span name builders
//!
//! ## Contract
//!
//! - `MarkVariant::Fn(ID) -> String`: canonical generated variant name for one
//!   browser mark id.
//! - `KeyVariant::Fn(Key) -> String`: canonical generated constant name for one
//!   property key.
//! - `SessionStart::Fn(Tier)`, `Error::Fn(Tier)` and
//!   `IPCSpan::Fn(Command, Error)`: OTel span names for session-start, error
//!   and Mountain IPC rows.
//! - `Word`: private canonical word spelling helper for mark variant segments.
//!
//! ## Limits
//!
//! - Pure string builders; no I/O and no state.

/// canonical generated variant name for one browser mark id
#[path = "Name/MarkVariant.rs"]
pub mod MarkVariant;

/// canonical generated constant name for one property key
#[path = "Name/KeyVariant.rs"]
pub mod KeyVariant;

/// OTel span name for a session-start event of one tier
#[path = "Name/SessionStart.rs"]
pub mod SessionStart;

/// OTel span name for an error event of one tier
#[path = "Name/Error.rs"]
pub mod Error;

/// OTel span name for one Mountain IPC invocation outcome
#[path = "Name/IPCSpan.rs"]
pub mod IPCSpan;

/// private canonical word spelling helper for mark variant segments
#[path = "Name/Word.rs"]
mod Word;

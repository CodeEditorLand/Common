//! # Telemetry::Capture: the three PostHog capture shapes
//!
//! ## Contract
//!
//! - Schema index: declares the `Capture` relation and its `Error`, `Event` and
//!   `Session` children only.
//! - `MUST NOT` define items here; each child owns its payload and refusals.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Capture::Event` owns the send
//!   and the gate, `Capture::Error` and `Capture::Session` build their event
//!   names and properties.

/// Emit `land:<tier>:error`.
pub mod Error;

/// Emit a named event with the standard identity properties.
pub mod Event;

/// Emit `land:<tier>:session:start`.
pub mod Session;

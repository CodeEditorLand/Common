//! # Telemetry::Capture: the three OTLP capture shapes
//!
//! ## Contract
//!
//! - Schema index: declares the `Capture` relation and its `Error`, `Event` and
//!   `Session` children only.
//! - `MUST NOT` define items here; each child owns its payload and refusals.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Capture::Event` owns the emit
//!   and the gate, `Capture::Error` and `Capture::Session` build their span
//!   names and attributes.

/// Emit `land:<tier>:error`.
pub mod Error;

/// Emit a named span with the caller's attributes.
pub mod Event;

/// Emit `land:<tier>:session:start`.
pub mod Session;

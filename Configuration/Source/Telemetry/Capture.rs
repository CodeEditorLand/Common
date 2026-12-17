//! # Telemetry::Capture: the three PostHog capture shapes
//!
//! ## What this is
//!
//! The three capture shapes every emitted event takes - named event, error,
//! session start - which share the tier stamp and identity properties and
//! differ only in event name and payload.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Capture::Error`,
//!   `Capture::Event` and `Capture::Session` own their payloads and refusals.
//! Schema index: `Capture` declares the `Capture` relation and its children.

/// Emit `land:<tier>:error`.
pub mod Error;

/// Emit a named event with the standard identity properties.
pub mod Event;

/// Emit `land:<tier>:session:start`.
pub mod Session;

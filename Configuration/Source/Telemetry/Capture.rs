//! # Telemetry::Capture: the three PostHog capture shapes
//!
//! Every event this crate emits is one of three shapes: a named event, an
//! error, or a session start. They share the tier stamp and the identity
//! properties, and differ only in the event name and the payload.
//!
//! Schema index: `Capture` declares the `Capture` relation and its children.

/// Emit `land:<tier>:error`.
pub mod Error;

/// Emit a named event with the standard identity properties.
pub mod Event;

/// Emit `land:<tier>:session:start`.
pub mod Session;

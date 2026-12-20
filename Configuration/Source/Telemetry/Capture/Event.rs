//! # Telemetry::Capture::Event: emit a named OTLP span
//!
//! ## Contract
//!
//! - `Fn(EventName, Properties)`: emits `EventName` as an OTLP span through
//!   `EmitOTLPSpan::Span::Fn` with the caller's `Properties` as string
//!   attributes.
//! - `MUST NOT` emit when `Allowed::OTLP::Fn()` is `false` (mechanism:
//!   `EmitOTLPSpan::Span::Fn` early return).
//!
//! ## Limits
//!
//! - `Properties` values are strings only.
//! - Fire-and-forget: no delivery guarantee and no result returned.
//! - A zero-duration span is emitted (start and end read back-to-back).

use crate::Telemetry::EmitOTLPSpan;

/// Captures a named event as an OTLP span.
///
/// # Parameters
/// * `EventName` - The span name (e.g., `"land:echo:session:start"`).
/// * `Properties` - Optional key-value pairs of additional span attributes.
pub fn Fn(EventName:&str, Properties:Option<Vec<(&str, &str)>>) {

	let Attributes:Vec<(&str, &str)> = Properties.unwrap_or_default();

	let Start = EmitOTLPSpan::Now::Fn();

	let End = EmitOTLPSpan::Now::Fn();

	EmitOTLPSpan::Span::Fn(EventName, Start, End, &Attributes);
}

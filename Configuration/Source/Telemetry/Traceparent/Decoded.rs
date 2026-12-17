//! # Telemetry::Traceparent::Decoded: one parsed crossing
//!
//! ## What this is
//!
//! The decoded traceparent pair: `TraceID`, `ParentSpanID` and the sampled
//! flag. The receiver opens a child span linked to `(TraceID, ParentSpanID)`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data struct; the traceparent parser
//!   owns validation of the header before construction.

/// A decoded crossing-id pair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// The trace ID from the header.
	pub TraceID:String,

	/// The parent span ID from the header.
	pub ParentSpanID:String,

	/// Whether the sampled flag was set.
	pub Sampled:bool,
}

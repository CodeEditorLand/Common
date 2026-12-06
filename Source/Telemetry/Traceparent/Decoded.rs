//! # Telemetry::Traceparent::Decoded: one parsed crossing
//!
//! The receiver opens a child span linked to `(TraceID, ParentSpanID)`.
//!
//! Exports: `Struct`.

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

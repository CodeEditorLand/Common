//! # Telemetry::Traceparent::Decoded: one parsed crossing
//!
//! ## Contract
//!
//! - `TraceparentDecoded` carries the `TraceID`, `ParentSpanID` and `Sampled`
//!   flag of one parsed header; the receiver opens a child span linked to
//!   `(TraceID, ParentSpanID)`.
//!
//! ## Limits
//!
//! - Nothing at this level: plain data struct; `Traceparent::Parse` owns
//!   validation of the header before construction.

/// A decoded crossing-id pair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceparentDecoded {
	/// The trace ID from the header.
	pub TraceID: String,

	/// The parent span ID from the header.
	pub ParentSpanID: String,

	/// Whether the sampled flag was set.
	pub Sampled: bool,
}

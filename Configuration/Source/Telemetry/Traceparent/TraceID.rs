//! # Telemetry::Traceparent::TraceID: the trace ID of this process
//!
//! ## Contract
//!
//! - `Fn() -> String`: returns the process trace ID delegated to
//!   `EmitOTLPSpan::TraceID::Fn`, the same 128-bit value the exporter uses, so
//!   callers stamping `$trace_id` or building a `traceparent` header read the
//!   same value.
//!
//! ## Limits
//!
//! - Does not mint or validate the ID; it returns the exporter's value
//!   verbatim.
//! - The inline `Test` module asserts agreement with the exporter and a
//!   32-character identifier.

use crate::Telemetry::EmitOTLPSpan;

/// The trace ID this process reports, from the same source the OTLP exporter
/// uses.
pub fn Fn() -> String { EmitOTLPSpan::TraceID::Fn().to_string() }

#[cfg(test)]
mod Test {
	use super::Fn;

	/// The value equals `EmitOTLPSpan::TraceID::Fn`.
	#[test]
	fn AgreesWithTheExporter() {
		assert_eq!(Fn(), crate::Telemetry::EmitOTLPSpan::TraceID::Fn());
	}

	/// The value is 32 characters long.
	#[test]
	fn IsA128BitIdentifier() {
		assert_eq!(Fn().len(), 32);
	}
}

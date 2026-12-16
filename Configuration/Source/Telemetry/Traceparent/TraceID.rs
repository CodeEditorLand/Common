//! # Telemetry::Traceparent::TraceID: the trace ID of this process
//!
//! One authority: the exporter's process trace ID. Public so callers wanting
//! to stamp `$trace_id` on a PostHog event, or build a `traceparent` header,
//! read the same value the exporter uses.
//!
//! ## Why it is a delegation
//!
//! The previous implementation hashed the process id and the clock separately
//! from the exporter, so it produced a *different* 128-bit value from the one
//! it documented as its source. Two values that were documented as one were in
//! fact two.
//!
//! Exports: `Fn`.

use crate::Telemetry::EmitOTLPSpan;

/// The trace ID this process reports, from the same source the OTLP exporter
/// uses.
pub fn Fn() -> String { EmitOTLPSpan::TraceID::Fn().to_string() }

#[cfg(test)]
mod Tests {

	use super::Fn;

	#[test]
	fn AgreesWithTheExporter() {
		assert_eq!(Fn(), crate::Telemetry::EmitOTLPSpan::TraceID::Fn());
	}

	#[test]
	fn IsA128BitIdentifier() {
		assert_eq!(Fn().len(), 32);
	}
}

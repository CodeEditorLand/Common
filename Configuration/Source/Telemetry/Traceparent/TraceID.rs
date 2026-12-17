//! # Telemetry::Traceparent::TraceID: the trace ID of this process
//!
//! ## What this is
//!
//! The process trace ID, delegated to `EmitOTLPSpan::TraceID::Fn()` so callers
//! stamping `$trace_id` on a PostHog event or building a `traceparent` header
//! read the same 128-bit value the exporter uses (the earlier implementation
//! hashed pid and clock separately and produced a different value).
//!
//! ## What it refuses
//!
//! - Nothing: it returns the exporter's value verbatim; tests assert agreement
//!   and a 32-character (128-bit) identifier.

use crate::Telemetry::EmitOTLPSpan;

/// The trace ID this process reports, from the same source the OTLP exporter
/// uses.
pub fn Fn() -> String { EmitOTLPSpan::TraceID::Fn().to_string() }

#[cfg(test)]
mod Test {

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

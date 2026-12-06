//! # Telemetry::Traceparent::TraceID: the trace ID of this process
//!
//! Bridge to the OTLP exporter's trace ID. Public so callers wanting to stamp
//! `$trace_id` on a PostHog event without going through the span pipeline can
//! read the same value the exporter uses.
//!
//! Exports: `Fn`.

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
};

use crate::Telemetry::EmitOTLPSpan;

/// The trace ID this process reports, derived from the same seeds as the OTLP
/// exporter so a separately-built span and a separately-built header agree.
pub fn Fn() -> String {
	let mut H = DefaultHasher::new();

	std::process::id().hash(&mut H);

	EmitOTLPSpan::Now::Fn().hash(&mut H);

	format!("{:032x}", H.finish() as u128)
}

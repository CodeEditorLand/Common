//! # Telemetry::EmitOTLPSpan::Now: the wall-clock nanosecond clock
//!
//! Span start and end are wall-clock (not monotonic) nanoseconds, matching the
//! OTLP JSON field names.
//!
//! Exports: `Fn`.

use std::time::{SystemTime, UNIX_EPOCH};

use FactoryMacro::T;

/// The current wall-clock time in nanoseconds since the Unix epoch.
pub fn Fn() -> u64 {
	T!(SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|D| D.as_nanos() as u64)
		|> Default)
}

//! # Telemetry::EmitOTLPSpan::Now: the wall-clock nanosecond clock
//!
//! ## What this is
//!
//! The current wall-clock (not monotonic) time in nanoseconds since the Unix
//! epoch, matching the OTLP JSON field names; span start and end both use it.
//!
//! ## What it refuses
//!
//! - A pre-epoch clock: `C!` maps a `duration_since(UNIX_EPOCH)` error to the
//!   default value rather than panicking.

use std::time::{SystemTime, UNIX_EPOCH};

/// The current wall-clock time in nanoseconds since the Unix epoch.
pub fn Fn() -> u64 {
	C!(SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|D| D.as_nanos() as u64)
		|> Default)
}

//! # Telemetry::EmitOTLPSpan::Now: the wall-clock nanosecond clock
//!
//! ## Contract
//!
//! - `Fn() -> u64`: returns the current wall-clock (not monotonic) time in
//!   nanoseconds since the Unix epoch, the unit of the OTLP JSON timestamp
//!   fields.
//! - `MUST NOT` panic on a pre-epoch clock: a `duration_since` error yields `0`
//!   (mechanism: the `Default` atom, `unwrap_or_default`).
//!
//! ## Limits
//!
//! - Not monotonic: a wall-clock adjustment moves the value backwards or
//!   forwards.
//! - Truncates the nanosecond count to 64 bits (mechanism: `as u64`).
//! - Resolution is the platform clock, not nanoseconds in practice.

use std::time::{SystemTime, UNIX_EPOCH};

/// The current wall-clock time in nanoseconds since the Unix epoch.
pub fn Fn() -> u64 {

	C!(SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|D| D.as_nanos() as u64)
		|> Default)
}

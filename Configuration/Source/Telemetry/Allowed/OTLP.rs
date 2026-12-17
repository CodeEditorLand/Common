//! # Telemetry::Allowed::OTLP: is the OTLP pipe open
//!
//! ## What this is
//!
//! The OTLP pipe gate: true only in a debug build with `Capture` and `Emit`
//! set. The span exporter consults it before opening a connection.
//!
//! ## What it refuses
//!
//! - A release build, or `Capture`/`Emit` off: returns `false` so no span
//!   connection is opened.

use super::Cached;

/// Returns `true` if the OTLP pipe is enabled (debug build + `Capture` +
/// `Emit`).
pub fn Fn() -> bool {
	if !cfg!(debug_assertions) {
		return false;
	}

	let C = Cached::Fn();

	C.Capture && C.Emit
}

//! # Telemetry::Allowed::OTLP: is the OTLP pipe open
//!
//! True only in a debug build with `Capture` and `Emit` set. The span exporter
//! consults this before opening a connection.
//!
//! Exports: `Fn`.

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

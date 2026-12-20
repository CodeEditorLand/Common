//! # Telemetry::Allowed::OTLP: is the OTLP pipe open
//!
//! ## Contract
//!
//! - `Fn() -> bool`: `true` only when the build has `debug_assertions` and the
//!   cached `Capture` and `Emit` are both `true`.
//! - Refuses a release build, `Capture=false` or `Emit=false` by returning
//!   `false` (mechanism: early `return` and `&&`).
//!
//! ## Limits
//!
//! - Does not open or test a collector connection: the flag is only the gate.
//! - Reads the process-cached configuration; an environment change after the
//!   first read is ignored.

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

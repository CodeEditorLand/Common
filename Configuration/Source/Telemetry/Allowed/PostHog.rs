//! # Telemetry::Allowed::PostHog: is the PostHog pipe open
//!
//! ## Contract
//!
//! - `Fn() -> bool`: `true` only when the build has `debug_assertions`, the
//!   cached `Capture` and `Report` are both `true`, and `Key` is non-empty.
//! - Refuses a release build, `Capture=false`, `Report=false` or an empty `Key`
//!   by returning `false` (mechanism: early `return` and `&&`).
//!
//! ## Limits
//!
//! - Does not validate the API key or contact PostHog: the flag is only the
//!   gate.
//! - Reads the process-cached configuration; an environment change after the
//!   first read is ignored.

use super::Cached;

/// Returns `true` if the PostHog pipe is enabled (debug build + `Capture`
/// + `Report` + non-empty API key).
pub fn Fn() -> bool {
	if !cfg!(debug_assertions) {
		return false;
	}

	let C = Cached::Fn();

	C.Capture && C.Report && !C.Key.is_empty()
}

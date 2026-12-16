//! # Telemetry::Allowed::PostHog: is the PostHog pipe open
//!
//! True only in a debug build with `Capture`, `Report` set and a non-empty API
//! key. Every `Capture::*::Fn` consults this before doing any work.
//!
//! Exports: `Fn`.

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

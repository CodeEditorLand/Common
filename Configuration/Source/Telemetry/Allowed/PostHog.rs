//! # Telemetry::Allowed::PostHog: is the PostHog pipe open
//!
//! ## What this is
//!
//! The PostHog pipe gate: true only in a debug build with `Capture`, `Report`
//! set and a non-empty API key. Every `Capture::*::Fn` consults it before
//! doing any work.
//!
//! ## What it refuses
//!
//! - A release build, `Capture`/`Report` off, or an empty key: returns
//!   `false` so no capture is sent.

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

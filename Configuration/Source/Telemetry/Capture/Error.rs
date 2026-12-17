//! # Telemetry::Capture::Error: emit `land:<tier>:error`
//!
//! ## What this is
//!
//! Captures the error event with `error_tag` and `error_message` properties;
//! the Errors & Reliability dashboard rolls these up across Mountain, Cocoon,
//! Sky and sidecars via `event LIKE 'land:%:error'`.
//!
//! ## What it refuses
//!
//! - Disabled telemetry: the global `Allowed::PostHog::Fn` gate makes this a
//!   no-op; a missing tier falls back to `common`.

use crate::Telemetry::{Capture, Client};

/// Captures a PostHog error event tagged with the current tier.
///
/// The event is emitted as `land:<tier>:error` with `error_tag` and
/// `error_message` properties. Respects the global telemetry gate
/// (`Allowed::PostHog::Fn`), so this is a no-op when telemetry is disabled.
///
/// # Parameters
/// * `Tag` - A short error category tag (e.g., `"io_error"`,
///   `"parse_failure"`).
/// * `Message` - A human-readable error description.
pub fn Fn(Tag:&str, Message:&str) {
	let TierStr =
		Client::Tier::Static.get().map(|T| T.AsStr()).unwrap_or("common");

	let EventName = format!("land:{}:error", TierStr);

	Capture::Event::Fn(
		&EventName,
		Some(vec![("error_tag", Tag), ("error_message", Message)]),
	);
}

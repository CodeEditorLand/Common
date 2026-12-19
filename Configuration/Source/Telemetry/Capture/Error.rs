//! # Telemetry::Capture::Error: emit `land:<tier>:error`
//!
//! ## Contract
//!
//! - `Fn(Tag, Message)`: emits the event `land:<tier>:error` with `error_tag` =
//!   `Tag` and `error_message` = `Message`, through `Capture::Event::Fn`.
//! - `MUST` fall back to the tier `common` when `Client::TierStatic` is unset
//!   (mechanism: `unwrap_or("common")`).
//! - `MUST NOT` send anything when the PostHog gate is closed or the client is
//!   unset (mechanism: `Capture::Event::Fn` returns early).
//!
//! ## Limits
//!
//! - Does not check the gate itself; `Capture::Event::Fn` owns the gate and the
//!   client check.
//! - Returns nothing: a failed capture is not reported to the caller.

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
		Client::TierStatic.get().map(|T| T.AsStr()).unwrap_or("common");

	let EventName = format!("land:{}:error", TierStr);

	Capture::Event::Fn(
		&EventName,
		Some(vec![("error_tag", Tag), ("error_message", Message)]),
	);
}

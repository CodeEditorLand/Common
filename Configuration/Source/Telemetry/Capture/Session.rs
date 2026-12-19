//! # Telemetry::Capture::Session: emit `land:<tier>:session:start`
//!
//! ## Contract
//!
//! - `Fn()`: emits the event `land:<tier>:session:start` with `pid`, `os` and
//!   `arch` properties, through `Capture::Event::Fn`.
//! - `MUST` fall back to the tier `common` when `Client::TierStatic` is unset
//!   (mechanism: `unwrap_or("common")`).
//! - `MUST NOT` send anything when the PostHog gate is closed or the client is
//!   unset (mechanism: `Capture::Event::Fn` returns early).
//!
//! ## Limits
//!
//! - Does not check the gate itself; `Capture::Event::Fn` owns the gate and the
//!   client check.
//! - Not idempotent: every call emits another event; `Initialize::Fn` is the
//!   caller that runs it once per process.

use crate::Telemetry::{Capture, Client};

/// Captures a session-start event for the current process.
///
/// Emitted as `land:<tier>:session:start` with `pid`, `os`, and `arch`
/// properties. Called once during boot by `Initialize::Fn`.
pub fn Fn() {
	let TierStr =
		Client::TierStatic.get().map(|T| T.AsStr()).unwrap_or("common");

	let EventName = format!("land:{}:session:start", TierStr);

	let PID = format!("{}", std::process::id());

	Capture::Event::Fn(
		&EventName,
		Some(vec![
			("pid", PID.as_str()),
			("os", std::env::consts::OS),
			("arch", std::env::consts::ARCH),
		]),
	);
}

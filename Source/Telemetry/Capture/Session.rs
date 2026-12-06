//! # Telemetry::Capture::Session: emit `land:<tier>:session:start`
//!
//! Carries pid / OS / arch. Called once by `Initialize::Fn` so the Boot &
//! Startup Performance dashboard sees one start event per sidecar process.
//!
//! Exports: `Fn`.

use crate::Telemetry::{Capture, Client};

/// Captures a session-start event for the current process.
///
/// Emitted as `land:<tier>:session:start` with `pid`, `os`, and `arch`
/// properties. Called once during boot by `Initialize::Fn`.
pub fn Fn() {
	let TierStr =
		Client::Tier::Static.get().map(|T| T.AsStr()).unwrap_or("common");

	let EventName = format!("land:{}:session:start", TierStr);

	let Pid = format!("{}", std::process::id());

	Capture::Event::Fn(
		&EventName,
		Some(vec![
			("pid", Pid.as_str()),
			("os", std::env::consts::OS),
			("arch", std::env::consts::ARCH),
		]),
	);
}

//! # Telemetry::Capture::Session: emit `land:<tier>:session:start`
//!
//! ## Contract
//!
//! - `Fn()`: emits the span `land:<tier>:session:start` with `pid`, `os` and
//!   `arch` attributes, through `Capture::Event::Fn`.
//! - `MUST` fall back to the tier `common` when `Client::TierStatic` is unset
//!   (mechanism: `unwrap_or("common")`).
//! - `MUST NOT` emit anything when the OTLP gate is closed (mechanism:
//!   `Capture::Event::Fn` delegates to the gated span exporter).
//!
//! ## Limits
//!
//! - Does not check the gate itself; `EmitOTLPSpan::Span::Fn` owns the gate.
//! - Not idempotent: every call emits another span; `Initialize::Fn` is the
//!   caller that runs it once per process.

use crate::Telemetry::{Capture, Client};

/// Captures a session-start span for the current process.
///
/// Emitted as `land:<tier>:session:start` with `pid`, `os`, and `arch`
/// attributes. Called once during boot by `Initialize::Fn`.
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

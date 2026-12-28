//! # Telemetry::Capture::Session: emit `land:<tier>:session:start`
//!
//! ## Contract
//!
//! - `Fn()`: emits the span `land:<tier>:session:start` with `pid`, `os` and
//!   `arch` attributes, through `Capture::Event::Try_Fn`.
//! - `MUST` fall back to the tier `common` when `Client::TierStatic` is unset
//!   (mechanism: `unwrap_or("common")`).
//! - `MUST NOT` emit anything when the OTLP gate is closed (mechanism:
//!   `Capture::Event::Try_Fn` delegates to the gated span exporter).
//!
//! ## Limits
//!
//! - Does not check the gate itself; `EmitOTLPSpan::Span::Fn` owns the gate.
//! - Not idempotent: every call emits another span; `Initialize::Fn` is the
//!   caller that runs it once per process.

/// Captures a session-start span for the current process.
///
/// Emitted as `land:<tier>:session:start` with `pid`, `os`, and `arch`
/// attributes. Called once during boot by `Initialize::Fn`.
pub fn Fn() {

	let Tier = Client::TierStatic.get().map(|T| T.AsStr()).unwrap_or("common");

	let Pid = format!("{}", std::process::id());

	let _ = Capture::Event::Try_Fn(
		&crate::Generated::TelemetrySchema::SessionStartName(Tier),

		Some(vec![
			(crate::Generated::TelemetrySchema::Keys::PID, Pid.as_str()),

			(crate::Generated::TelemetrySchema::Keys::OS, std::env::consts::OS),

			(
				crate::Generated::TelemetrySchema::Keys::Arch,

				std::env::consts::ARCH,
			),
		]),
	);
}

use crate::Telemetry::{Capture, Client};

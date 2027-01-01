//! # Telemetry::Initialize: sidecar boot
//!
//! ## Contract
//!
//! - `Fn(Tier::Enum)`: stores `Tier` in `Client::TierStatic` on the first call
//!   and emits the session-start OTLP span once; a second call logs a warning
//!   naming the kept tier and emits nothing (idempotent across calls).
//! - `MUST NOT` emit when `Allowed::OTLP::Fn()` is `false` (mechanism:
//!   `Capture::Event::Try_Fn` and `EmitOTLPSpan::Span::Fn` return early).
//!
//! ## Limits
//!
//! - A second call never overwrites the stored tier; it is reported with
//!   `log::warn!` instead of being silently discarded.

/// Initializes the telemetry infrastructure for a given sidecar tier.
///
/// Stores `Tier` in `Client::TierStatic` and emits the session-start span on
/// the first call; a second call warns and emits nothing.
pub async fn Fn(Tier:Tier::TelemetryTier) {

	match Client::TierStatic.set(Tier) {
		Ok(()) => {
			Capture::Session::Fn();
		},

		Err(_) => {
			log::warn!(
				target:"Common::Telemetry",

				"telemetry already initialised; keeping the first tier ({})",

				Tier.AsStr()
			);
		},
	}
}

use crate::Telemetry::{Capture, Client, Tier};

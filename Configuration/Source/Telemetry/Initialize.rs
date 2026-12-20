//! # Telemetry::Initialize: sidecar boot
//!
//! ## Contract
//!
//! - `Fn(Tier::Enum)`: stores `Tier` in `Client::TierStatic` and emits the
//!   session-start OTLP span when the OTLP gate is open.
//! - `MUST NOT` emit when `Allowed::OTLP::Fn()` is `false` (mechanism:
//!   `Capture::Event::Fn` and `EmitOTLPSpan::Span::Fn` return early).
//!
//! ## Limits
//!
//! - Does not overwrite a stored tier: `OnceLock::set` rejects a second write
//!   and the result is discarded.
//! - Not idempotent across calls: when the gate is open, every call emits
//!   another session-start span through `Capture::Session::Fn`.

use crate::Telemetry::{Capture, Client, Tier};

/// Initializes the telemetry infrastructure for a given sidecar tier.
///
/// Stores `Tier` in `Client::TierStatic` and emits the session-start span.
pub async fn Fn(Tier:Tier::Enum) {
	let _ = Client::TierStatic.set(Tier);

	Capture::Session::Fn();
}

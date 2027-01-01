//! # Telemetry::Allowed::Delivery: is off-device delivery open
//!
//! ## Contract
//!
//! - `Fn() -> bool`: `true` only when the cached `Capture` and `Emit` are both
//!   `true`.
//! - `MUST NOT` require `debug_assertions`: unlike `Allowed::OTLP` (the dev
//!   capture pipe), off-device delivery is gated by runtime consent in
//!   `Telemetry::Consent`, so a release build can deliver consented telemetry.
//! - Refuses `Capture=false` or `Emit=false` by returning `false` (mechanism:
//!   `&&`).
//!
//! ## Limits
//!
//! - Does not open or test a collector connection: the flag is only the gate.
//! - Reads the process-cached configuration; an environment change after the
//!   first read is ignored.
//! - Does not read the user's telemetry level or the product switch;
//!   `Telemetry::Consent` owns that decision and `Telemetry::Delivery` combines
//!   both gates.

/// Returns `true` if the off-device telemetry pipe is enabled (`Capture` and
/// `Emit`).
pub fn Fn() -> bool {

	let C = Cached::Fn();

	C.Capture && C.Emit
}

use super::Cached;

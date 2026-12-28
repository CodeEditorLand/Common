//! # Telemetry::Capture::Error: emit `land:<tier>:error`
//!
//! ## Contract
//!
//! - `Fn(Tag, Message)`: emits the span `land:<tier>:error` with `error_tag` =
//!   `Tag` and `error_message` = `Message`, through `Capture::Event::Try_Fn`.
//! - `MUST` fall back to the tier `common` when `Client::TierStatic` is unset
//!   (mechanism: `unwrap_or("common")`).
//! - `MUST NOT` emit anything when the OTLP gate is closed (mechanism:
//!   `Capture::Event::Try_Fn` delegates to the gated span exporter).
//!
//! ## Limits
//!
//! - Does not check the gate itself; `EmitOTLPSpan::Span::Fn` owns the gate.
//! - Returns nothing: a failed emit is not reported to the caller.

/// Captures an error span tagged with the current tier.
///
/// # Parameters
/// * `Tag` - A short error category tag (e.g., `"io_error"`,
///   `"parse_failure"`).
/// * `Message` - A human-readable error description.
pub fn Fn(Tag:&str, Message:&str) {

	let Tier = Client::TierStatic.get().map(|T| T.AsStr()).unwrap_or("common");

	let _ = Capture::Event::Try_Fn(
		&crate::Generated::TelemetrySchema::ErrorName(Tier),

		Some(vec![
			(crate::Generated::TelemetrySchema::Keys::ErrorTag, Tag),

			(crate::Generated::TelemetrySchema::Keys::ErrorMessage, Message),
		]),
	);
}

use crate::Telemetry::{Capture, Client};

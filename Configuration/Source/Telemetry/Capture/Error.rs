//! # Telemetry::Capture::Error: emit `land:<tier>:error`
//!
//! ## Contract
//!
//! - `Fn(Tag, Message)`: emits the span `land:<tier>:error` with `error_tag` =
//!   `Tag` and `error_message` = `Message`, through `Capture::Event::Fn`.
//! - `MUST` fall back to the tier `common` when `Client::TierStatic` is unset
//!   (mechanism: `unwrap_or("common")`).
//! - `MUST NOT` emit anything when the OTLP gate is closed (mechanism:
//!   `Capture::Event::Fn` delegates to the gated span exporter).
//!
//! ## Limits
//!
//! - Does not check the gate itself; `EmitOTLPSpan::Span::Fn` owns the gate.
//! - Returns nothing: a failed emit is not reported to the caller.

use crate::Telemetry::{Capture, Client};

/// Captures an error span tagged with the current tier.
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

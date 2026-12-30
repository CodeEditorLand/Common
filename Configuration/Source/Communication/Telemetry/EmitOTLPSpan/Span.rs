//! # Telemetry::EmitOTLPSpan::Span: emit one OTLP span
//!
//! ## Contract
//!
//! - `Fn(Name, StartNano, EndNano, Attributes)`: when `Allowed::OTLP::Fn()` is
//!   `true` and the circuit breaker `Available::Static` is closed, resolves the
//!   tier (`Client::TierStatic`, fallback `common`) and delegates one span to
//!   `Console::Telemetry::Emit::Traces::Span_Gated::Fn` with its gate forced
//!   open.
//! - `MUST NOT` emit when `Allowed::OTLP::Fn()` is `false` or
//!   `Available::Static` is open (mechanism: early `return`).
//! - `MUST` pass no error to the exporter, so the span status is `Unset` (code
//!   0) (mechanism: the `None` error argument).
//! - `Payload::Fn(...) -> String`: builds the OTLP JSON body for one span:
//!   `resourceSpans` with `service.name` `land-editor-<Tier>`, the
//!   `Common::Generated::BuildInfo::Telemetry_Attributes` projection
//!   (`service.version`, `land.build.channel`, `land.build.kind`,
//!   `land.build.platform`), `land.tier`, scope `land.<Tier>`, and one span
//!   with `kind` 1, status code 0 and the OTLP field names `traceId` and
//!   `spanId` (mechanism: `serde_json::json!` escapes every string).
//!
//! ## Limits
//!
//! - `Payload` is private and exercised only by the test module: `Fn` does not
//!   call it, because emission goes through
//!   `Console::Telemetry::Emit::Traces::Span_Gated::Fn`.
//! - Does not consult `Endpoint::Parse::Fn`: the endpoint splitter is not on
//!   the emit path; the breaker flag is read here, but only the exporter that
//!   observes a delivery failure can open it.
//! - Fire-and-forget: no delivery guarantee and no result returned.
//! - Attributes are string-valued only (`stringValue`).

/// Build the OTLP JSON body for one span.
mod Payload;

/// Emit one OTLP span as a raw HTTP POST to the OTLP collector.
///
/// Delegates to `Console::Telemetry::Emit::Traces::Span_Gated::Fn` with the
/// gate forced open once `Allowed::OTLP::Fn()` has passed and the `Available`
/// circuit breaker is closed.
///
/// `StartNano` / `EndNano` are wall-clock (not monotonic) nanosecond
/// timestamps - use `Now::Fn()` from the caller's start.
///
/// # Parameters
/// * `Name` - The span name (e.g., `"ipc:request"`, `"file:read"`).
/// * `StartNano` - Wall-clock start timestamp in nanoseconds.
/// * `EndNano` - Wall-clock end timestamp in nanoseconds.
/// * `Attributes` - Key-value pairs of span attributes.
pub fn Fn(Name:&str, StartNano:u64, EndNano:u64, Attributes:&[(&str, &str)]) {

	if !Allowed::OTLP::Fn()

		|| !Available::Static.load(std::sync::atomic::Ordering::Relaxed)

	{
		return;
	}

	Console::Telemetry::Emit::Traces::Span_Gated::Fn(
		Name,

		Client::TierStatic.get().map(|T| T.AsStr()).unwrap_or("common"),

		StartNano,

		EndNano,

		Attributes,

		None,

		true,
	);
}

/// Proves the payload uses the OTLP field names, carries an `Unset` status,
/// escapes strings, and stamps the producer version.
#[cfg(test)]
mod Test;

use crate::Telemetry::{Allowed, Client, EmitOTLPSpan::Available};

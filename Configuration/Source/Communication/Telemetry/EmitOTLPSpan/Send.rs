//! # Telemetry::EmitOTLPSpan::Send: the shared span emission delegate
//!
//! ## Contract
//!
//! - `Fn(Name, StartNano, EndNano, Attributes, Error)`: when the
//!   `Available::Static` circuit breaker is closed, resolves the tier
//!   (`Client::TierStatic`, fallback `common`) and delegates one span to
//!   `Console::Telemetry::Emit::Traces::Span_Gated::Fn` with its gate forced
//!   open.
//! - `MUST NOT` emit when `Available::Static` is open (mechanism: early
//!   `return`).
//! - Carries the caller's `Error` so an error event gets status code 2 and the
//!   `error` attribute; `None` keeps status `Unset` (code 0).
//!
//! ## Limits
//!
//! - Does not evaluate consent or the build gate: `EmitOTLPSpan::Span::Fn`
//!   (debug capture) and `Telemetry::Delivery` (consent-gated delivery) own the
//!   gates that call this delegate.
//! - Fire-and-forget: no delivery guarantee and no result returned.
//! - Attributes are string-valued only.
//!
//! Because: one delegate owns the breaker read and tier resolution for both
//! the dev capture pipe and the off-device delivery pipeline.

/// Emit one span through the Console pipe when the circuit breaker is closed.
pub fn Fn(
	Name:&str,

	StartNano:u64,

	EndNano:u64,

	Attributes:&[(&str, &str)],

	Error:Option<&str>,
) {
	if !super::Available::Static.load(std::sync::atomic::Ordering::Relaxed) {
		return;
	}

	Console::Telemetry::Emit::Traces::Span_Gated::Fn(
		Name,

		crate::Telemetry::Client::TierStatic
			.get()
			.map(|Tier| Tier.AsStr())
			.unwrap_or("common"),

		StartNano,

		EndNano,

		Attributes,

		Error,

		true,
	);
}

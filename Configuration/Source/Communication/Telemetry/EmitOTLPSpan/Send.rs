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
//! - `Batch(Spans, StartNano, EndNano)`: emits one queued batch in order; each
//!   `(Name, Attributes, Error)` row is emitted as one span through `Fn`, so
//!   the same breaker, tier, gate and error rules apply per span.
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
//! - `Batch` is additive: a batch of N spans emits N spans (there is no single
//!   multi-span OTLP request on the Console pipe today).
//!
//! Because: one delegate owns the breaker read and tier resolution for both
//! the dev capture pipe and the off-device delivery pipeline.

/// Emit one span through the Console pipe when the circuit breaker is closed.
pub fn Fn(
	Name: &str,

	StartNano: u64,

	EndNano: u64,

	Attributes: &[(&str, &str)],

	Error: Option<&str>,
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

/// Emit one batch of telemetry spans through the Console pipe when the circuit
/// breaker is closed: each `(Name, Attributes, Error)` row is emitted as one
/// span under the process tier, in queue order, through the same per-span
/// delegate as `Fn`.
pub fn Batch(
	Spans: &[(&str, &[(String, String)], Option<&str>)],

	StartNano: u64,

	EndNano: u64,
) {
	if !super::Available::Static.load(std::sync::atomic::Ordering::Relaxed) {
		return;
	}

	for (Name, Owned, Error) in Spans {
		let Attributes: Vec<(&str, &str)> = Owned
			.iter()
			.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
			.collect();

		Fn(Name, StartNano, EndNano, &Attributes, *Error);
	}
}

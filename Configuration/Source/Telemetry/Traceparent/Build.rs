//! # Telemetry::Traceparent::Build: build an outgoing header
//!
//! ## Contract
//!
//! - `Fn() -> String`: returns `00-<trace_id>-<span_id>-01` from the process
//!   trace ID (`TraceID::Fn`), a fresh 64-bit span ID, `Version::Const` and
//!   `Sampled::Const`.
//! - `MUST NOT` emit an all-zero span ID (mechanism: `EmitOTLPSpan::Rand::Fn`
//!   loops until the random `u64` is nonzero).
//!
//! ## Limits
//!
//! - Span uniqueness across calls is probabilistic; no check rejects a repeated
//!   span ID.
//! - Trace ID stability is owned by `TraceID::Fn`.
//!
//! Implementation detail: `FreshSpanID` is a private helper used only by `Fn`.

use crate::Telemetry::EmitOTLPSpan;

use super::{Sampled, TraceID, Version};

/// Formats a fresh nonzero span identifier as 16 lowercase hex digits for one
/// crossing.
fn FreshSpanID() -> String { format!("{:016x}", EmitOTLPSpan::Rand::Fn()) }

/// Builds a W3C `traceparent` header value for an outgoing crossing.
///
/// Same trace ID across the whole process; fresh span ID per call.
/// Example: `00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01`
pub fn Fn() -> String {

	let TraceID = TraceID::Fn();

	let SpanID = FreshSpanID();

	format!("{}-{}-{}-{}", Version::Const, TraceID, SpanID, Sampled::Const)
}

#[cfg(test)]
mod Test {
	use super::Fn;

	/// 8 consecutive calls do not all return the same header.
	#[test]
	fn UsesAFreshSpanID() {
		let First = Fn();

		let mut Different = false;

		for _ in 0..8 {
			if Fn() != First {
				Different = true;
			}
		}

		assert!(Different, "span IDs repeated across calls");
	}

	/// The header has four parts and the span ID has a nonzero hex digit.
	#[test]
	fn SpanIDIsNotZero() {
		let Header = Fn();

		let Parts:Vec<&str> = Header.split('-').collect();

		assert_eq!(Parts.len(), 4);

		assert!(Parts[2].chars().any(|Character| Character != '0'));
	}
}

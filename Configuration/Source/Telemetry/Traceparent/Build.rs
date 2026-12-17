//! # Telemetry::Traceparent::Build: build an outgoing header
//!
//! ## What this is
//!
//! Builds a W3C `traceparent` header value from the process trace ID
//! (`TraceID::Fn`), a fresh random 64-bit span ID per call, version `00` and
//! the sampled flag `01`.
//!
//! ## What it refuses
//!
//! - A zero or repeated span ID: `Rand::Fn` retries until nonzero; tests
//!   assert a four-part header with a nonzero, varying span ID.

use crate::Telemetry::EmitOTLPSpan;
use super::{Sampled, TraceID, Version};

/// A fresh nonzero span identifier for one crossing.
fn FreshSpanID() -> String { format!("{:016x}", EmitOTLPSpan::Rand::Fn()) }

/// Build a W3C `traceparent` header value for an outgoing crossing.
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

	#[test]
	fn SpanIDIsNotZero() {
		let Header = Fn();

		let Parts:Vec<&str> = Header.split('-').collect();

		assert_eq!(Parts.len(), 4);

		assert!(Parts[2].chars().any(|Character| Character != '0'));
	}
}

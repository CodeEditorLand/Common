//! # Telemetry::Traceparent::Build: build an outgoing header
//!
//! The trace ID is the exporter's process trace ID, so a header and a span
//! name the same trace. The span ID is a fresh random value per call.
//!
//! ## Why random
//!
//! The previous span ID hashed the thread id and the clock, which is
//! deterministic and repeats under the same inputs. A span ID only needs to be
//! unique, and `rand` is already a declared dependency.
//!
//! Exports: `Fn`.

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
mod Tests {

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

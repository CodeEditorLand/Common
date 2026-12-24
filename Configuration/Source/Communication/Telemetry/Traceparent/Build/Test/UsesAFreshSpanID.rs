//! # Telemetry::Traceparent::Build::Test::UsesAFreshSpanID: 8 consecutive calls do not all return the same header

use super::super::Fn;

/// 8 consecutive calls do not all return the same header.
#[test]
fn Fn() {
	let First = Fn();

	let mut Different = false;

	for _ in 0..8 {
		if Fn() != First {
			Different = true;
		}
	}

	assert!(Different, "span IDs repeated across calls");
}

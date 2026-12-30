//! # Telemetry::Traceparent::Build::Test::UsesAFreshSpanID: 8 consecutive calls do not all return the same header

/// 8 consecutive calls do not all return the same header.
#[test]
fn Fn() {

	let First = super::super::Fn();

	let mut Different = false;

	for _ in 0..8 {
		if super::super::Fn() != First {
			Different = true;
		}
	}

	assert!(Different, "span IDs repeated across calls");
}

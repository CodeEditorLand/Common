//! # Telemetry::Traceparent::Build::Test::SpanIDIsNotZero: the header has four parts and a nonzero span ID

/// The header has four parts and the span ID has a nonzero hex digit.
#[test]
fn Fn() {

	let Header = super::super::Fn();

	let Parts:Vec<&str> = Header.split('-').collect();

	assert_eq!(Parts.len(), 4);

	assert!(Parts[2].chars().any(|Character| Character != '0'));
}

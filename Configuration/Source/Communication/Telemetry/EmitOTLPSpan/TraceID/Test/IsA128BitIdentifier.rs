//! # Telemetry::EmitOTLPSpan::TraceID::Test::IsA128BitIdentifier: the value is 32 ASCII hex digits

/// The value is 32 ASCII hex digits with at least one nonzero digit.
#[test]
fn Fn() {

	let Value = super::super::Fn();

	assert_eq!(Value.len(), 32);

	assert!(Value.chars().all(|Character| Character.is_ascii_hexdigit()));

	assert!(Value.chars().any(|Character| Character != '0'));
}

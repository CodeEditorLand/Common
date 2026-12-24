//! # Telemetry::Configuration::Test::RecognisedFalsehoods: false, 0, off, no parse as Some(false)

/// `false`, `0`, `off`, `no` in any case and with surrounding space parse
/// as `Some(false)`.
#[test]
fn Fn() {
	for Value in ["false", "FALSE", "0", "off", "no", " false "] {
		assert_eq!(
			ParseBool(Value),
			Some(false),
			"{Value:?} should be false"
		);
	}
}

use super::super::ParseBool::Fn as ParseBool;

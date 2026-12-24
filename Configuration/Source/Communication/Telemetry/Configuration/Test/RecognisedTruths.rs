//! # Telemetry::Configuration::Test::RecognisedTruths: true, 1, on, yes parse as Some(true)

use super::super::ParseBool::Fn as ParseBool;

/// `true`, `1`, `on`, `yes` in any case and with surrounding space parse
/// as `Some(true)`.
#[test]
fn Fn() {
	for Value in ["true", "TRUE", "True", "1", "on", "yes", "  true  "] {
		assert_eq!(
			ParseBool(Value),
			Some(true),
			"{Value:?} should be true"
		);
	}
}

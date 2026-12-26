//! # Telemetry::Configuration::Test::UnrecognisedIsNotConsent: unrecognised values parse to None

/// A typo, an empty string and an out-of-vocabulary number are not
/// consent: each parses to `None`.
#[test]
fn Fn() {

	for Value in ["", "   ", "flase", "2", "maybe", "enabled", "n"] {
		assert_eq!(ParseBool(Value), None, "{Value:?} must not parse");
	}
}

use super::super::ParseBool::Fn as ParseBool;

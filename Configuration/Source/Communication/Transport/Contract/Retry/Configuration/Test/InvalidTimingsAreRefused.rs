//! # Transport::Retry::Configuration::Test::InvalidTimingsAreRefused: Validate accepts defaults and refuses invalid timings

use std::time::Duration;

use super::super::Struct;

/// `Validate` accepts the defaults and refuses zero attempts, zero delays
/// and a maximum delay below the base delay.
#[test]
fn Fn() {
	assert!(Struct::default().Validate().is_ok());

	assert!(
		Struct { MaximumAttempts:0, ..Struct::default() }
			.Validate()
			.is_err()
	);

	assert!(
		Struct { BaseDelay:Duration::ZERO, ..Struct::default() }
			.Validate()
			.is_err()
	);

	assert!(
		Struct { MaximumDelay:Duration::ZERO, ..Struct::default() }
			.Validate()
			.is_err()
	);

	assert!(
		Struct {
			BaseDelay:Duration::from_secs(5),

			MaximumDelay:Duration::from_secs(1),
			..Struct::default()
		}
		.Validate()
		.is_err()
	);
}

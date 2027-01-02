//! # Transport::Retry::Configuration::Test::InvalidTimingsAreRefused: Validate accepts defaults and refuses invalid timings

/// `Validate` accepts the defaults and refuses zero attempts, zero delays
/// and a maximum delay below the base delay.
#[test]
fn Fn() {
	assert!(RetryConfigurationRow::default().Validate().is_ok());

	assert!(
		RetryConfigurationRow {
			MaximumAttempts: 0,
			..RetryConfigurationRow::default()
		}
			.Validate()
			.is_err()
	);

	assert!(
		RetryConfigurationRow {
			BaseDelay: Duration::ZERO,
			..RetryConfigurationRow::default()
		}
		.Validate()
		.is_err()
	);

	assert!(
		RetryConfigurationRow {
			MaximumDelay: Duration::ZERO,
			..RetryConfigurationRow::default()
		}
		.Validate()
		.is_err()
	);

	assert!(
		RetryConfigurationRow {
			BaseDelay: Duration::from_secs(5),

			MaximumDelay: Duration::from_secs(1),
			..RetryConfigurationRow::default()
		}
		.Validate()
		.is_err()
	);
}

use std::time::Duration;

use super::super::RetryConfigurationRow;

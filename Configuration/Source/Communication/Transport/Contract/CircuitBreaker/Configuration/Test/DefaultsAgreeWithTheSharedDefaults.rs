//! # Transport::CircuitBreaker::Configuration::Test::DefaultsAgreeWithTheSharedDefaults: projected defaults equal Struct::default

/// The projected defaults equal `Struct::default` for threshold and
/// reset timeout.
#[test]
fn Fn() {
	let View = CircuitBreakerConfigurationRow::from(
		&Config::MessageConfiguration::default(),
	);

	let Fallback = CircuitBreakerConfigurationRow::default();

	assert_eq!(View.FailureThreshold, Fallback.FailureThreshold);

	assert_eq!(View.ResetTimeout, Fallback.ResetTimeout);
}

use super::super::CircuitBreakerConfigurationRow;
use crate::Transport::Config;

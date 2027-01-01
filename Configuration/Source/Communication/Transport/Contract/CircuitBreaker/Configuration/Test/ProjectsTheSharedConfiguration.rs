//! # Transport::CircuitBreaker::Configuration::Test::ProjectsTheSharedConfiguration: the view projects the shared threshold and reset timeout

/// The view projects the shared threshold and reset timeout and keeps
/// the default success threshold.
#[test]
fn Fn() {

	let Shared = Config::MessageConfiguration::default()
		.WithCircuitBreakerThreshold(9)
		.WithCircuitBreakerResetTimeout(Duration::from_secs(15));

	let View = CircuitBreakerConfigurationRow::from(&Shared);

	assert_eq!(View.FailureThreshold, 9);

	assert_eq!(View.ResetTimeout, Duration::from_secs(15));

	assert_eq!(View.SuccessThreshold, 2);
}

use std::time::Duration;

use super::super::CircuitBreakerConfigurationRow;

use crate::Transport::Config;

//! # Transport::CircuitBreaker::Configuration::ImplDefault: default thresholds

impl Default for super::CircuitBreakerConfigurationRow {
	fn default() -> Self {
		Self {
			FailureThreshold: 5,

			ResetTimeout: Duration::from_secs(60),

			SuccessThreshold: 2,
		}
	}
}

use std::time::Duration;

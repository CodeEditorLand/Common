//! # Transport::CircuitBreaker::Configuration::ImplDefault: default thresholds

use std::time::Duration;

impl Default for super::Struct {
	fn default() -> Self {
		Self {
			FailureThreshold:5,

			ResetTimeout:Duration::from_secs(60),

			SuccessThreshold:2,
		}
	}
}

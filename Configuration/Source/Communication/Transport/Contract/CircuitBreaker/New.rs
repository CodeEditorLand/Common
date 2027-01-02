//! # Transport::CircuitBreaker::New: creates a new circuit breaker with the given configuration

impl super::ContractCircuitBreaker {
	/// Creates a new circuit breaker with the given configuration.
	pub fn New(
		Configuration: super::Configuration::CircuitBreakerConfigurationRow,
	) -> Self {
		Self::With_Clock(
			Configuration,
			Arc::new(Hosted::Time::System_Clock::System_Clock::New()),
		)
	}

	/// Creates a new circuit breaker over an injected clock.
	pub fn With_Clock(
		Configuration: super::Configuration::CircuitBreakerConfigurationRow,

		Clock: Arc<dyn Hosted::Time::Clock::Clock>,
	) -> Self {
		Self {
			Configuration,

			Clock,

			FailureCount: 0,

			HalfOpenSuccesses: 0,

			IsOpen: false,

			OpenedAt: None,
		}
	}
}

use std::sync::Arc;

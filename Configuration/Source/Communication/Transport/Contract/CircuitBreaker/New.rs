//! # Transport::CircuitBreaker::New: creates a new circuit breaker with the given configuration

impl super::Struct {

	/// Creates a new circuit breaker with the given configuration.
	pub fn New(Configuration:super::Configuration::Struct) -> Self {
		Self {
			Configuration,

			FailureCount:0,

			HalfOpenSuccesses:0,

			IsOpen:false,

			OpenedAt:None,
		}
	}
}

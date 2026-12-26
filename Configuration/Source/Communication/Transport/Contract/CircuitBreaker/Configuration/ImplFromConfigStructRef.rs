//! # Transport::CircuitBreaker::Configuration::ImplFromConfigStructRef: project the shared transport configuration onto the breaker view

/// Project the shared transport configuration onto the breaker view.
///
/// `Transport::Config` owns the failure threshold and reset timeout; this
/// type is the breaker's view of them. `SuccessThreshold` has no shared
/// field, so it keeps its own default.
impl From<&crate::Transport::Config::Struct> for super::Struct {

	fn from(Config:&crate::Transport::Config::Struct) -> Self {
		Self {
			FailureThreshold:Config.CircuitBreakerFailureThreshold,

			ResetTimeout:Config.CircuitBreakerResetTimeout,

			SuccessThreshold:Self::default().SuccessThreshold,
		}
	}
}

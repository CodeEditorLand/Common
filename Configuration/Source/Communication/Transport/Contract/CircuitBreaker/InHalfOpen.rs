//! # Transport::CircuitBreaker::InHalfOpen: whether the circuit is open and ResetTimeout has elapsed

impl super::ContractCircuitBreaker {
	/// Whether the circuit is open and `ResetTimeout` has elapsed (half-open:
	/// probes are allowed).
	pub(super) fn InHalfOpen(&self) -> bool {
		self.IsOpen
			&& self.OpenedAt.is_some_and(|At| {
				self.Clock.Uptime().saturating_sub(At)
					>= self.Configuration.ResetTimeout
			})
	}
}

use Hosted::Time::Clock::Clock as _;

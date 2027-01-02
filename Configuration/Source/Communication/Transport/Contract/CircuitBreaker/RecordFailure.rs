//! # Transport::CircuitBreaker::RecordFailure: records a failed request, potentially opening the circuit

impl super::ContractCircuitBreaker {
	/// Records a failed request, potentially opening the circuit; a failure in
	/// half-open reopens it and restarts `ResetTimeout`.
	pub fn RecordFailure(&mut self) {
		if self.IsOpen {
			if self.InHalfOpen() {
				self.HalfOpenSuccesses = 0;

				self.OpenedAt = Some(self.Clock.Uptime());
			}

			return;
		}

		self.FailureCount += 1;

		if self.FailureCount >= self.Configuration.FailureThreshold {
			self.IsOpen = true;

			self.OpenedAt = Some(self.Clock.Uptime());

			self.HalfOpenSuccesses = 0;
		}
	}
}

use Hosted::Time::Clock::Clock as _;

//! # Transport::CircuitBreaker::RecordSuccess: records a successful request

impl super::ContractCircuitBreaker {

	/// Records a successful request. In half-open, probes count toward
	/// `SuccessThreshold` and the circuit closes when it is reached; in closed
	/// state the failure counter resets.
	pub fn RecordSuccess(&mut self) {
		if self.IsOpen {
			if self.InHalfOpen() {
				self.HalfOpenSuccesses =
					self.HalfOpenSuccesses.saturating_add(1);

				if self.HalfOpenSuccesses >= self.Configuration.SuccessThreshold
				{
					self.IsOpen = false;

					self.OpenedAt = None;

					self.HalfOpenSuccesses = 0;

					self.FailureCount = 0;
				}
			}

			return;
		}

		self.FailureCount = 0;

		self.HalfOpenSuccesses = 0;
	}
}

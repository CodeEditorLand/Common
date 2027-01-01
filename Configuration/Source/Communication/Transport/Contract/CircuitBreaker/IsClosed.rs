//! # Transport::CircuitBreaker::IsClosed: returns true if the circuit allows requests through

impl super::ContractCircuitBreaker {

	/// Returns `true` if the circuit allows requests through: closed, or open
	/// with `ResetTimeout` elapsed (half-open probe).
	pub fn IsClosed(&self) -> bool { !self.IsOpen || self.InHalfOpen() }
}

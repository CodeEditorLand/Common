//! # Transport::Strategy::Metrics::SuccessRate: Struct method

use crate::Transport::Strategy::Breaker;

use super::super::Struct;

impl Struct {
	/// Computes the success rate as a percentage (0-100).
	pub fn SuccessRate(&self) -> Option<f64> {
	let Total = self.RequestsTotal;

	if Total == 0 {
		None
	} else {
		Some((self.RequestsSuccessful as f64 / Total as f64) * 100.0)
	}
	}
}

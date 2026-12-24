//! # Transport::Strategy::Metrics::IncrementRequestFailure: Struct method

use crate::Transport::Strategy::Breaker;

use super::super::Struct;

impl Struct {
	/// Increments the RequestsTotal and RequestsFailed counters.
	pub fn IncrementRequestFailure(&mut self) {
	self.RequestsTotal += 1;

	self.RequestsFailed += 1;
	}
}

//! # Transport::Strategy::Metrics::Reset: Struct method

impl Struct {

	/// Resets all cumulative metrics to zero.
	pub fn Reset(&mut self) { *self = Self::New(); }
}

use crate::Transport::Strategy::Breaker;

use super::super::Struct;

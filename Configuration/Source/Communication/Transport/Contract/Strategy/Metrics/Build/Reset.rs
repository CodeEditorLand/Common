//! # Transport::Strategy::Metrics::Reset: Struct method

use crate::Transport::Strategy::Breaker;

use super::super::Struct;

impl Struct {
	/// Resets all cumulative metrics to zero.
	pub fn Reset(&mut self) { *self = Self::New(); }
}

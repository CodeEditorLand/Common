//! # Transport::Strategy::Metrics::AverageLatency: Struct method

use crate::Transport::Strategy::Breaker;

use super::super::Struct;

impl Struct {
	/// Computes the average request latency in milliseconds.
	pub fn AverageLatency(&self) -> Option<f64> {
	let (Count, Sum, _) = self.LatencyMillisecondsHistogram?;

	if Count == 0 { None } else { Some(Sum / Count as f64) }
	}
}

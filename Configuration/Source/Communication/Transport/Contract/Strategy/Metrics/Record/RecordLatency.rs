//! # Transport::Strategy::Metrics::RecordLatency: Struct method

impl Struct {

	/// Records a request latency sample.
	pub fn RecordLatency(&mut self, LatencyMilliseconds:f64) {
		let (Count, Sum, SumSquared) =
			self.LatencyMillisecondsHistogram.get_or_insert((0, 0.0, 0.0));

		*Count += 1;
		*Sum += LatencyMilliseconds;
		*SumSquared += LatencyMilliseconds * LatencyMilliseconds;
	}
}

use crate::Transport::Strategy::Breaker;

use super::super::Struct;

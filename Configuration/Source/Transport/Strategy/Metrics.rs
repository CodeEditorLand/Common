//! # Transport::Strategy::Metrics: what the transport has done
//!
//! ## What this is
//!
//! Cumulative transport counters (requests, successes, failures, notifications,
//! connections, bytes), the typed circuit-breaker state and an online latency
//! histogram stored as `(count, sum, sum of squares)` so percentiles need no
//! sample buffer.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain metrics struct; the transport owns
//!   recording and the histogram owns the arithmetic.

use super::Breaker;

/// Transport performance metrics.
#[derive(Debug, Clone, Default)]
pub struct Struct {
	/// Total number of requests sent (including retries).
	pub RequestsTotal:u64,

	/// Total number of successful requests (2xx/OK responses).
	pub RequestsSuccessful:u64,

	/// Total number of failed requests (excludes timeouts/retries).
	pub RequestsFailed:u64,

	/// Total number of notifications sent.
	pub NotificationsSent:u64,

	/// Total number of connections established (includes reconnections).
	pub ConnectionsEstablished:u64,

	/// Total number of connection failures.
	pub ConnectionFailures:u64,

	/// Total bytes sent (compressed size if compression enabled).
	pub BytesSent:u64,

	/// Total bytes received (compressed size if compression enabled).
	pub BytesReceived:u64,

	/// Current circuit-breaker state.
	///
	/// Typed, not a packed integer: a fresh metrics container reports `Closed`
	/// (the state a new transport is in), and the field cannot carry an
	/// undocumented high half.
	pub CircuitBreakerState:Breaker::Enum,

	/// Histogram of request latencies in milliseconds (p50, p95, p99).
	/// Stored as (count, sum, sum of squares) for online variance calculation.
	pub LatencyMillisecondsHistogram:Option<(u64, f64, f64)>,

	/// Current active connections (gauge).
	pub ActiveConnections:u32,

	/// Current pending requests (gauge).
	pub PendingRequests:u32,
}

impl Struct {
	/// Creates a new, empty metrics container.
	pub fn New() -> Self { Self::default() }

	/// Resets all cumulative metrics to zero.
	pub fn Reset(&mut self) { *self = Self::New(); }

	/// Computes the success rate as a percentage (0-100).
	pub fn SuccessRate(&self) -> Option<f64> {
		let Total = self.RequestsTotal;

		if Total == 0 {
			None
		} else {
			Some((self.RequestsSuccessful as f64 / Total as f64) * 100.0)
		}
	}

	/// Computes the average request latency in milliseconds.
	pub fn AverageLatency(&self) -> Option<f64> {
		let (Count, Sum, _) = self.LatencyMillisecondsHistogram?;

		if Count == 0 { None } else { Some(Sum / Count as f64) }
	}

	/// Computes the 95th percentile latency from the histogram.
	pub fn LatencyPercentile95(&self) -> Option<f64> {
		let (Count, Mean, SumSquared) = self.LatencyMillisecondsHistogram?;

		if Count < 20 {
			return None;
		}

		let StandardDeviation =
			((SumSquared / Count as f64) - (Mean * Mean)).sqrt();

		Some(Mean + 1.645 * StandardDeviation)
	}

	/// Records a request latency sample.
	pub fn RecordLatency(&mut self, LatencyMilliseconds:f64) {
		let (Count, Sum, SumSquared) =
			self.LatencyMillisecondsHistogram.get_or_insert((0, 0.0, 0.0));

		*Count += 1;
		*Sum += LatencyMilliseconds;
		*SumSquared += LatencyMilliseconds * LatencyMilliseconds;
	}

	/// Increments the RequestsTotal and RequestsSuccessful counters.
	pub fn IncrementRequestSuccess(&mut self) {
		self.RequestsTotal += 1;

		self.RequestsSuccessful += 1;
	}

	/// Increments the RequestsTotal and RequestsFailed counters.
	pub fn IncrementRequestFailure(&mut self) {
		self.RequestsTotal += 1;

		self.RequestsFailed += 1;
	}

	/// Updates the circuit breaker state.
	pub fn SetCircuitBreakerState(&mut self, State:Breaker::Enum) {
		self.CircuitBreakerState = State;
	}

	/// The current circuit-breaker state.
	pub fn CircuitBreaker(&self) -> Breaker::Enum { self.CircuitBreakerState }
}

#[cfg(test)]
mod Test {

	use super::{Breaker, Struct};

	/// A new metrics container must not claim the breaker is open: the state a
	/// new transport is in is `Closed`.
	#[test]
	fn DefaultsToClosed() {
		assert_eq!(Struct::New().CircuitBreaker(), Breaker::Enum::Closed);
	}

	#[test]
	fn StateIsTyped() {
		let mut Metrics = Struct::New();

		Metrics.SetCircuitBreakerState(Breaker::Enum::Open);

		assert_eq!(Metrics.CircuitBreaker(), Breaker::Enum::Open);

		Metrics.SetCircuitBreakerState(Breaker::Enum::HalfOpen);

		assert_eq!(Metrics.CircuitBreaker(), Breaker::Enum::HalfOpen);

		Metrics.SetCircuitBreakerState(Breaker::Enum::Closed);

		assert_eq!(Metrics.CircuitBreaker(), Breaker::Enum::Closed);
	}

	/// `Reset` returns the breaker state to the initial one, not to a stale
	/// value.
	#[test]
	fn ResetClearsTheState() {
		let mut Metrics = Struct::New();

		Metrics.SetCircuitBreakerState(Breaker::Enum::Open);

		Metrics.Reset();

		assert_eq!(Metrics.CircuitBreaker(), Breaker::Enum::Closed);
	}
}

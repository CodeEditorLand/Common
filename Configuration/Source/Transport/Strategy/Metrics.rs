//! # Transport::Strategy::Metrics: what the transport has done
//!
//! ## Contract
//!
//! - `Struct` holds cumulative request, notification, connection and byte
//!   counters, the typed `CircuitBreakerState` (default `Closed`), an optional
//!   latency histogram stored as `(count, sum, sum of squares)`, and the
//!   `ActiveConnections`/`PendingRequests` gauges.
//! - `New() -> Self` and `Reset() -> ()`: start or restore the default state,
//!   including `Closed` breaker and no histogram.
//! - `SuccessRate() -> Option<f64>` and `AverageLatency() -> Option<f64>`:
//!   return `None` when there is no denominator/sample.
//! - `LatencyPercentile95() -> Option<f64>`: returns `None` when the histogram
//!   is absent or has fewer than 20 samples; otherwise computes an estimate
//!   from the stored `(count, sum, sum of squares)`.
//! - `RecordLatency`, `IncrementRequestSuccess`, `IncrementRequestFailure`,
//!   `SetCircuitBreakerState` update the matching counter/state.
//!
//! ## Limits
//!
//! - `LatencyPercentile95` is an algebraic estimate over the moments, not an
//!   exact percentile.
//! - The struct is not synchronized; concurrent recording is the caller's
//!   responsibility.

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

	/// Computes a 95th-percentile estimate from the stored `(count, sum, sum
	/// of squares)`; returns `None` when fewer than 20 samples are recorded.
	pub fn LatencyPercentile95(&self) -> Option<f64> {
		let (Count, Sum, SumSquared) = self.LatencyMillisecondsHistogram?;

		if Count < 20 {
			return None;
		}

		let Mean = Sum / Count as f64;

		let Variance = (SumSquared / Count as f64 - Mean * Mean).max(0.0);

		Some(Mean + 1.645 * Variance.sqrt())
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
	//! # Transport::Strategy::Metrics::Test: breaker state and reset
	//!
	//! ## Contract
	//!
	//! - Proves a new metrics container reports `Closed`,
	//!   `SetCircuitBreakerState` round-trips, and `Reset` restores the default
	//!   state.
	//!
	//! ## Limits
	//!
	//! - Test-only; it does not exercise latency or counter arithmetic.

	use super::{Breaker, Struct};

	/// A new metrics container must not claim the breaker is open: the state a
	/// new transport is in is `Closed`.
	#[test]
	fn DefaultsToClosed() {
		assert_eq!(Struct::New().CircuitBreaker(), Breaker::Enum::Closed);
	}

	/// Setting a breaker state is reflected by `CircuitBreaker`.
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

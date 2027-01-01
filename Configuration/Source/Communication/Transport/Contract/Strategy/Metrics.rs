//! # Transport::Strategy::Metrics: what the transport has done
//!
//! ## Contract
//!
//! - `StrategyMetricsRow` holds cumulative request, notification, connection
//!   and byte counters, the typed `CircuitBreakerState` (default `Closed`), an
//!   optional latency histogram stored as `(count, sum, sum of squares)`, and
//!   the `ActiveConnections`/`PendingRequests` gauges.
//! - `Build::New::Fn() -> Self` and `Build::Reset::Fn() -> ()`: start or
//!   restore the default state, including `Closed` breaker and no histogram.
//! - `Read::SuccessRate::Fn() -> Option<f64>` and `Read::AverageLatency::Fn()
//!   -> Option<f64>`: return `None` when there is no denominator/sample.
//! - `Read::LatencyPercentile95::Fn() -> Option<f64>`: returns `None` when the
//!   histogram is absent or has fewer than 20 samples; otherwise computes an
//!   estimate from the stored `(count, sum, sum of squares)`.
//! - `Record::RecordLatency::Fn`, `Record::IncrementRequestSuccess::Fn`,
//!   `Record::IncrementRequestFailure::Fn`,
//!   `Record::SetCircuitBreakerState::Fn` update the matching counter/state.
//!
//! ## Limits
//!
//! - `LatencyPercentile95` is an algebraic estimate over the moments, not an
//!   exact percentile.
//! - The struct is not synchronized; concurrent recording is the caller's
//!   responsibility.

/// Transport performance metrics.
#[derive(Debug, Clone, Default)]
pub struct StrategyMetricsRow {
	/// Total number of requests sent (including retries).
	pub RequestsTotal: u64,

	/// Total number of successful requests (2xx/OK responses).
	pub RequestsSuccessful: u64,

	/// Total number of failed requests (excludes timeouts/retries).
	pub RequestsFailed: u64,

	/// Total number of notifications sent.
	pub NotificationsSent: u64,

	/// Total number of connections established (includes reconnections).
	pub ConnectionsEstablished: u64,

	/// Total number of connection failures.
	pub ConnectionFailures: u64,

	/// Total bytes sent (compressed size if compression enabled).
	pub BytesSent: u64,

	/// Total bytes received (compressed size if compression enabled).
	pub BytesReceived: u64,

	/// Current circuit-breaker state.
	///
	/// Typed, not a packed integer: a fresh metrics container reports `Closed`
	/// (the state a new transport is in), and the field cannot carry an
	/// undocumented high half.
	pub CircuitBreakerState: Breaker::StrategyBreaker,

	/// Histogram of request latencies in milliseconds (p50, p95, p99).
	/// Stored as (count, sum, sum of squares) for online variance calculation.
	pub LatencyMillisecondsHistogram: Option<(u64, f64, f64)>,

	/// Current active connections (gauge).
	pub ActiveConnections: u32,

	/// Current pending requests (gauge).
	pub PendingRequests: u32,
}

/// Construction and reset.
pub mod Build;

/// Counter and state updates.
pub mod Record;

/// Counter and latency reads.
pub mod Read;

/// Breaker state and reset tests.
#[cfg(test)]
mod Test;

use crate::Transport::Strategy::Breaker;

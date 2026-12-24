//! # Transport::Strategy::Metrics::Read: counter and latency reads

/// Computes the average request latency in milliseconds.
pub mod AverageLatency;

/// The current circuit-breaker state.
pub mod CircuitBreaker;

/// Computes a 95th-percentile latency estimate.
pub mod LatencyPercentile95;

/// Computes the success rate as a percentage (0-100).
pub mod SuccessRate;

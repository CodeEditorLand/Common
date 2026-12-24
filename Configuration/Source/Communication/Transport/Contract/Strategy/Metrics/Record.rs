//! # Transport::Strategy::Metrics::Record: counter and state updates

/// Increments the RequestsTotal and RequestsFailed counters.
pub mod IncrementRequestFailure;

/// Increments the RequestsTotal and RequestsSuccessful counters.
pub mod IncrementRequestSuccess;

/// Records a request latency sample.
pub mod RecordLatency;

/// Updates the circuit breaker state.
pub mod SetCircuitBreakerState;

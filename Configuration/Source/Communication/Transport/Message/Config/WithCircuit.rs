//! # Transport::Config::WithCircuit: circuit-breaker, health-check and metrics builders

/// Sets the circuit-breaker reset timeout.
pub mod WithCircuitBreakerResetTimeout;

/// Sets the circuit-breaker failure threshold.
pub mod WithCircuitBreakerThreshold;

/// Sets the health-check interval.
pub mod WithHealthCheckInterval;

/// Sets whether health checks are enabled.
pub mod WithHealthChecksEnabled;

/// Sets whether metrics collection is enabled.
pub mod WithMetricsEnabled;

//! # Transport::Config: the transport settings
//!
//! ## Contract
//!
//! - `MessageConfiguration` holds the global transport settings:
//!   `DefaultTimeout`, retry attempts/base/max/jitter, circuit-breaker
//!   threshold and reset timeout, health-check flags, metrics flag,
//!   transport-specific overrides, and allowed/forbidden transport lists.
//! - `EffectiveRetryDelay(Attempt)` returns a delay no greater than
//!   `RetryMaximumDelay`, including after jitter (mechanism: clamp before and
//!   after jitter).
//! - `IsAllowed(TransportKind)` refuses forbidden transports and, when
//!   `AllowedTransports` is non-empty, any transport not listed (mechanism:
//!   list membership checks).
//! - Builder methods consume and return `Self`; `Default` supplies the
//!   documented defaults.
//!
//! ## Limits
//!
//! - Does not enforce timeouts, retries, health checks or the circuit breaker;
//!   the breaker, retry strategy and transports own enforcing the values.
//! - Jitter in `EffectiveRetryDelay` is derived from the system clock's
//!   subsecond nanoseconds, not from a random source.

/// Global transport configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageConfiguration {
	/// Default timeout for requests that don't specify one.
	pub DefaultTimeout: Duration,

	/// Maximum number of retry attempts for retryable errors.
	pub MaximumRetries: u32,

	/// Base retry delay for exponential backoff.
	pub RetryBaseDelay: Duration,

	/// Maximum retry delay cap (prevents extremely long backoffs).
	pub RetryMaximumDelay: Duration,

	/// Whether retry with jitter is enabled (recommended for distributed
	/// systems).
	pub RetryJitterEnabled: bool,

	/// Circuit breaker failure threshold (number of consecutive failures
	/// before opening).
	pub CircuitBreakerFailureThreshold: u32,

	/// Circuit breaker reset timeout (how long to wait before half-open).
	pub CircuitBreakerResetTimeout: Duration,

	/// Whether health checks are enabled.
	pub HealthChecksEnabled: bool,

	/// Health check interval (how often to perform health checks).
	pub HealthCheckInterval: Duration,

	/// Metrics collection enabled flag.
	pub MetricsEnabled: bool,

	/// Transport-specific configuration overrides.
	#[serde(skip_serializing_if = "BBTreeMap::is_empty")]
	pub TransportConfigurations:
		BBTreeMap<Type::TransportMessageEnum, serde_json::Value>,

	/// Allowed transport types for auto-selection.
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub AllowedTransports: Vec<Type::TransportMessageEnum>,

	/// Forbidden transport types (never used even if available).
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub ForbiddenTransports: Vec<Type::TransportMessageEnum>,
}

/// Construction and defaults.
pub mod Build;

/// Effective timeout, retry delay and transport allowance reads.
pub mod Read;

/// Retry and timeout builders.
pub mod WithRetry;

/// Circuit-breaker, health-check and metrics builders.
pub mod WithCircuit;

/// Transport-list and per-transport configuration builders.
pub mod WithTransport;

/// Transport configuration defaults, builder and retry-delay tests.
#[cfg(test)]
mod Test;

use std::time::Duration;

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

use crate::Transport::Type;

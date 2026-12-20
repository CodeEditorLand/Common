//! # Transport::Config: the transport settings
//!
//! ## Contract
//!
//! - `Struct` holds the global transport settings: `DefaultTimeout`, retry
//!   attempts/base/max/jitter, circuit-breaker threshold and reset timeout,
//!   health-check flags, metrics flag, transport-specific overrides, and
//!   allowed/forbidden transport lists.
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

use std::{collections::HashMap, time::Duration};

use serde::{Deserialize, Serialize};

use super::Type;

/// Global transport configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {

	/// Default timeout for requests that don't specify one.
	pub DefaultTimeout:Duration,

	/// Maximum number of retry attempts for retryable errors.
	pub MaximumRetries:u32,

	/// Base retry delay for exponential backoff.
	pub RetryBaseDelay:Duration,

	/// Maximum retry delay cap (prevents extremely long backoffs).
	pub RetryMaximumDelay:Duration,

	/// Whether retry with jitter is enabled (recommended for distributed
	/// systems).
	pub RetryJitterEnabled:bool,

	/// Circuit breaker failure threshold (number of consecutive failures
	/// before opening).
	pub CircuitBreakerFailureThreshold:u32,

	/// Circuit breaker reset timeout (how long to wait before half-open).
	pub CircuitBreakerResetTimeout:Duration,

	/// Whether health checks are enabled.
	pub HealthChecksEnabled:bool,

	/// Health check interval (how often to perform health checks).
	pub HealthCheckInterval:Duration,

	/// Metrics collection enabled flag.
	pub MetricsEnabled:bool,

	/// Transport-specific configuration overrides.
	#[serde(skip_serializing_if = "HashMap::is_empty")]
	pub TransportConfigurations:HashMap<Type::Enum, serde_json::Value>,

	/// Allowed transport types for auto-selection.
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub AllowedTransports:Vec<Type::Enum>,

	/// Forbidden transport types (never used even if available).
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub ForbiddenTransports:Vec<Type::Enum>,
}

impl Default for Struct {

	fn default() -> Self {
		Self {
			AllowedTransports:Vec::new(),

			CircuitBreakerFailureThreshold:5,

			CircuitBreakerResetTimeout:Duration::from_secs(60),

			DefaultTimeout:Duration::from_secs(30),

			ForbiddenTransports:Vec::new(),

			HealthCheckInterval:Duration::from_secs(30),

			HealthChecksEnabled:true,

			MaximumRetries:3,

			MetricsEnabled:true,

			RetryBaseDelay:Duration::from_millis(100),

			RetryJitterEnabled:true,

			RetryMaximumDelay:Duration::from_secs(10),

			TransportConfigurations:HashMap::new(),
		}
	}
}

impl Struct {

	/// Creates a new `Struct` with default values.
	pub fn New() -> Self { Self::default() }

	/// Sets the default request timeout.
	pub fn WithDefaultTimeout(mut self, Timeout:Duration) -> Self {
		self.DefaultTimeout = Timeout;

		self
	}

	/// Sets the maximum number of retry attempts.
	pub fn WithMaximumRetries(mut self, MaximumRetries:u32) -> Self {
		self.MaximumRetries = MaximumRetries;

		self
	}

	/// Sets the base retry delay for exponential backoff.
	pub fn WithRetryBaseDelay(mut self, Delay:Duration) -> Self {
		self.RetryBaseDelay = Delay;

		self
	}

	/// Sets the maximum retry delay cap.
	pub fn WithRetryMaximumDelay(mut self, Delay:Duration) -> Self {
		self.RetryMaximumDelay = Delay;

		self
	}

	/// Enables or disables retry jitter.
	pub fn WithRetryJitter(mut self, Enabled:bool) -> Self {
		self.RetryJitterEnabled = Enabled;

		self
	}

	/// Sets the circuit breaker failure threshold.
	pub fn WithCircuitBreakerThreshold(mut self, Threshold:u32) -> Self {
		self.CircuitBreakerFailureThreshold = Threshold;

		self
	}

	/// Sets the circuit breaker reset timeout.
	pub fn WithCircuitBreakerResetTimeout(mut self, Timeout:Duration) -> Self {
		self.CircuitBreakerResetTimeout = Timeout;

		self
	}

	/// Enables or disables health checks.
	pub fn WithHealthChecksEnabled(mut self, Enabled:bool) -> Self {
		self.HealthChecksEnabled = Enabled;

		self
	}

	/// Sets the health check interval.
	pub fn WithHealthCheckInterval(mut self, Interval:Duration) -> Self {
		self.HealthCheckInterval = Interval;

		self
	}

	/// Enables or disables metrics collection.
	pub fn WithMetricsEnabled(mut self, Enabled:bool) -> Self {
		self.MetricsEnabled = Enabled;

		self
	}

	/// Adds a transport-specific configuration override.
	pub fn WithTransportConfiguration(
		mut self,

		TransportKind:Type::Enum,

		Configuration:serde_json::Value,
	) -> Self {
		self.TransportConfigurations.insert(TransportKind, Configuration);

		self
	}

	/// Gets the transport-specific configuration for the given type, if any.
	pub fn GetTransportConfiguration(
		&self,

		TransportKind:Type::Enum,
	) -> Option<&serde_json::Value> {
		self.TransportConfigurations.get(&TransportKind)
	}

	/// Sets the allowed transport types for auto-selection.
	pub fn WithAllowedTransports(mut self, Transports:Vec<Type::Enum>) -> Self {
		self.AllowedTransports = Transports;

		self
	}

	/// Adds a forbidden transport type.
	pub fn AddForbiddenTransport(mut self, TransportKind:Type::Enum) -> Self {
		self.ForbiddenTransports.push(TransportKind);

		self
	}

	/// Alias for `AddForbiddenTransport`.
	pub fn WithForbiddenTransport(self, TransportKind:Type::Enum) -> Self {
		self.AddForbiddenTransport(TransportKind)
	}

	/// Checks if a transport type is allowed by this configuration.
	pub fn IsAllowed(&self, TransportKind:Type::Enum) -> bool {
		if self.ForbiddenTransports.contains(&TransportKind) {
			return false;
		}

		if self.AllowedTransports.is_empty() {
			true
		} else {
			self.AllowedTransports.contains(&TransportKind)
		}
	}

	/// Gets the effective timeout for a request, considering request-specific
	/// overrides.
	pub fn EffectiveTimeout(
		&self,

		RequestTimeoutMilliseconds:Option<u64>,
	) -> Duration {
		RequestTimeoutMilliseconds
			.map(Duration::from_millis)
			.unwrap_or(self.DefaultTimeout)
	}

	/// Gets the effective retry delay for a given attempt number, considering
	/// jitter.
	///
	/// The configured maximum is a hard ceiling: jitter may shorten a delay,
	/// never push it past the cap.
	pub fn EffectiveRetryDelay(&self, Attempt:u32) -> Duration {
		let Multiplier = 1u32.checked_shl(Attempt.min(30)).unwrap_or(u32::MAX);

		let mut Delay = self
			.RetryBaseDelay
			.checked_mul(Multiplier)
			.unwrap_or(self.RetryMaximumDelay);

		if Delay > self.RetryMaximumDelay {
			Delay = self.RetryMaximumDelay;
		}

		if self.RetryJitterEnabled {
			let Nanoseconds = std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|Duration| Duration.subsec_nanos())
				.unwrap_or(0);

			let JitterAmount = Delay.as_millis() as f64 * 0.25;

			let AdjustedMilliseconds = (Delay.as_millis() as f64
				+ ((Nanoseconds % 1000) as f64 / 500.0 - 1.0) * JitterAmount)
				.max(1.0) as u64;

			Delay = Duration::from_millis(AdjustedMilliseconds);
		}

		// Apply the cap after jitter as well: a positive jitter term must not
		// turn a bounded backoff into an unbounded one.
		if Delay > self.RetryMaximumDelay {
			Delay = self.RetryMaximumDelay;
		}

		Delay
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	/// The defaults are a 30 s timeout, 3 retries, health checks enabled and
	/// metrics enabled.
	#[test]
	fn TestTransportConfigDefaults() {
		let Configuration = Struct::default();

		assert_eq!(Configuration.DefaultTimeout, Duration::from_secs(30));

		assert_eq!(Configuration.MaximumRetries, 3);

		assert!(Configuration.HealthChecksEnabled);

		assert!(Configuration.MetricsEnabled);
	}

	/// The builder overrides timeout, retry count and jitter on the returned
	/// value.
	#[test]
	fn TestTransportConfigBuilder() {
		let Configuration = Struct::default()
			.WithDefaultTimeout(Duration::from_secs(60))
			.WithMaximumRetries(5)
			.WithRetryJitter(false);

		assert_eq!(Configuration.DefaultTimeout, Duration::from_secs(60));

		assert_eq!(Configuration.MaximumRetries, 5);

		assert!(!Configuration.RetryJitterEnabled);
	}

	/// Forbidding a transport wins over an empty allowed list; a non-empty
	/// allowed list restricts selection to its members.
	#[test]
	fn TestIsAllowed() {
		let Configuration = Struct::default();

		assert!(Configuration.IsAllowed(Type::Enum::gRPC));

		let Configuration =
			Configuration.WithForbiddenTransport(Type::Enum::gRPC);

		assert!(!Configuration.IsAllowed(Type::Enum::gRPC));

		assert!(Configuration.IsAllowed(Type::Enum::IPC));

		let Configuration =
			Configuration.WithAllowedTransports(vec![Type::Enum::IPC]);

		assert!(!Configuration.IsAllowed(Type::Enum::gRPC));

		assert!(Configuration.IsAllowed(Type::Enum::IPC));
	}

	/// A request timeout overrides the default; `None` falls back to the
	/// default.
	#[test]
	fn TestEffectiveTimeout() {
		let Configuration =
			Struct::default().WithDefaultTimeout(Duration::from_secs(30));

		assert_eq!(
			Configuration.EffectiveTimeout(None),

			Duration::from_secs(30)
		);

		assert_eq!(
			Configuration.EffectiveTimeout(Some(5000)),

			Duration::from_millis(5000)
		);
	}

	/// Without jitter the delay doubles per attempt and saturates at the
	/// configured maximum.
	#[test]
	fn TestEffectiveRetryDelay() {
		let Configuration = Struct::default()
			.WithRetryBaseDelay(Duration::from_millis(100))
			.WithRetryMaximumDelay(Duration::from_secs(10))
			.WithRetryJitter(false);

		assert_eq!(
			Configuration.EffectiveRetryDelay(0),

			Duration::from_millis(100)
		);

		assert_eq!(
			Configuration.EffectiveRetryDelay(1),

			Duration::from_millis(200)
		);

		assert_eq!(
			Configuration.EffectiveRetryDelay(2),

			Duration::from_millis(400)
		);

		assert_eq!(
			Configuration.EffectiveRetryDelay(10),

			Duration::from_secs(10)
		);
	}

	/// Jitter is a fraction of the delay and never lifts the result above the
	/// configured ceiling.
	#[test]
	fn JitterNeverExceedsTheCap() {
		let Maximum = Duration::from_secs(10);

		let Configuration = Struct::default()
			.WithRetryBaseDelay(Maximum)
			.WithRetryMaximumDelay(Maximum)
			.WithRetryJitter(true);

		for Attempt in [0, 1, 4, 10, 30] {
			for _ in 0..64 {
				let Delay = Configuration.EffectiveRetryDelay(Attempt);

				assert!(
					Delay <= Maximum,

					"attempt {Attempt} produced {Delay:?} above the \
					 {Maximum:?} cap"
				);

				assert!(
					!Delay.is_zero(),

					"attempt {Attempt} produced a zero delay"
				);
			}
		}
	}

	/// A maximum below the base delay is still the ceiling: the delay is
	/// clamped before any jitter is applied.
	#[test]
	fn MaximumBelowBaseStillWins() {
		let Configuration = Struct::default()
			.WithRetryBaseDelay(Duration::from_secs(30))
			.WithRetryMaximumDelay(Duration::from_secs(2))
			.WithRetryJitter(false);

		assert_eq!(
			Configuration.EffectiveRetryDelay(0),

			Duration::from_secs(2)
		);
	}
}

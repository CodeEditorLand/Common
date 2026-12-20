//! # Transport::Strategy::Code: the error taxonomy
//!
//! ## Contract
//!
//! - `Enum` is the closed transport error taxonomy: 100 `ConnectionFailed`
//!   through 114 `ConfigurationError` as `#[repr(u16)]` discriminants; the
//!   numeric values MUST NOT be renumbered.
//! - `IsRetryable() -> bool` is `true` only for `ConnectionFailed`, `Timeout`,
//!   `RateLimited` and `RemoteError`.
//! - `RecommendedRetryDelayMilliseconds() -> u64` returns 1000, 500, 2000 and
//!   300 ms for those four codes and `0` for every other code.
//! - Refuses an unknown variant name on deserialize (mechanism: serde derive).
//!
//! ## Limits
//!
//! - The serde derive encodes variant names, not the numeric discriminants.
//! - A code says nothing about commit state; `Retry::Decision` owns whether a
//!   failure may be replayed.
//! - The recommended delay is a constant hint, not a computed backoff.

use serde::{Deserialize, Serialize};

/// Transport-specific error codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u16)]
pub enum Enum {

	/// Connection to endpoint failed or was lost.
	ConnectionFailed = 100,

	/// Operation timed out.
	Timeout = 101,

	/// Target endpoint not found/service unavailable.
	NotFound = 102,

	/// Invalid request format or parameters.
	InvalidRequest = 103,

	/// Remote endpoint returned an application error.
	RemoteError = 104,

	/// Message too large for transport.
	MessageTooLarge = 105,

	/// Encryption/decryption failed.
	EncryptionError = 106,

	/// Serialization/deserialization failed.
	SerializationError = 107,

	/// Authentication/authorization failed.
	Unauthorized = 108,

	/// Rate limit exceeded.
	RateLimited = 109,

	/// Feature not supported by this transport.
	NotSupported = 110,

	/// Internal transport error (bug, corrupted state).
	InternalError = 111,

	/// Circuit breaker is open; request rejected.
	CircuitBreakerOpen = 112,

	/// Stream already in use or closed.
	StreamError = 113,

	/// Configuration error (invalid settings).
	ConfigurationError = 114,
}

impl Enum {

	/// Returns `true` if this error code is retryable.
	pub fn IsRetryable(&self) -> bool {
		matches!(
			self,

			Enum::ConnectionFailed
				| Enum::Timeout
				| Enum::RateLimited
				| Enum::RemoteError
		)
	}

	/// Returns the recommended retry delay in milliseconds for this error.
	pub fn RecommendedRetryDelayMilliseconds(&self) -> u64 {
		match self {
			Enum::ConnectionFailed => 1000,

			Enum::Timeout => 500,

			Enum::RateLimited => 2000,

			Enum::RemoteError => 300,

			_ => 0,
		}
	}
}

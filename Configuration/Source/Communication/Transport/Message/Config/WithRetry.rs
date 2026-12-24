//! # Transport::Config::WithRetry: retry and timeout builders

/// Sets the default timeout.
pub mod WithDefaultTimeout;

/// Sets the maximum number of retry attempts.
pub mod WithMaximumRetries;

/// Sets the base retry delay.
pub mod WithRetryBaseDelay;

/// Sets whether retry jitter is enabled.
pub mod WithRetryJitter;

/// Sets the maximum retry delay.
pub mod WithRetryMaximumDelay;

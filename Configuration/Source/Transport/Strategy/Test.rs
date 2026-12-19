//! # Transport::Strategy::Test: error codes and metrics
//!
//! ## Contract
//!
//! - Proves `ConnectionFailed`, `Timeout` and `RateLimited` are retryable while
//!   `InvalidRequest` and `NotFound` are not, and pins the recommended delays
//!   (1000, 500, 2000 ms; 0 for non-retryable).
//! - `MUST NOT` return a nonzero delay for a non-retryable code.
//!
//! ## Limits
//!
//! - Test-only; it covers `Code::Enum` predicates, not metrics recording.
//! - Test identities: `TestRetryableErrorCodes`,
//!   `TestErrorRecommendedDelays`.

use super::Code;

/// The retryable and non-retryable classifications are pinned.
#[test]
fn TestRetryableErrorCodes() {
	assert!(Code::Enum::ConnectionFailed.IsRetryable());

	assert!(Code::Enum::Timeout.IsRetryable());

	assert!(Code::Enum::RateLimited.IsRetryable());

	assert!(!Code::Enum::InvalidRequest.IsRetryable());

	assert!(!Code::Enum::NotFound.IsRetryable());
}

/// The recommended delay for each retryable code and zero otherwise.
#[test]
fn TestErrorRecommendedDelays() {
	assert_eq!(
		Code::Enum::ConnectionFailed.RecommendedRetryDelayMilliseconds(),
		1000
	);

	assert_eq!(Code::Enum::Timeout.RecommendedRetryDelayMilliseconds(), 500);

	assert_eq!(
		Code::Enum::RateLimited.RecommendedRetryDelayMilliseconds(),
		2000
	);

	assert_eq!(
		Code::Enum::InvalidRequest.RecommendedRetryDelayMilliseconds(),
		0
	);
}

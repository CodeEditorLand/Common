//! # Transport::Strategy::Test: error codes and metrics
//!
//! ## What this is
//!
//! The test-only module covering retryable error codes and recommended retry
//! delays; test identities preserved: `TestRetryableErrorCodes`,
//! `TestErrorRecommendedDelays`.
//!
//! ## What it refuses
//!
//! - Nothing: it is test-only; non-retryable codes are asserted to return
//!   `false` and a zero delay.

use super::Code;

#[test]
fn TestRetryableErrorCodes() {
	assert!(Code::Enum::ConnectionFailed.IsRetryable());

	assert!(Code::Enum::Timeout.IsRetryable());

	assert!(Code::Enum::RateLimited.IsRetryable());

	assert!(!Code::Enum::InvalidRequest.IsRetryable());

	assert!(!Code::Enum::NotFound.IsRetryable());
}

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

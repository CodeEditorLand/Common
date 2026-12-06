//! # Transport::Strategy::Tests: error codes and metrics
//!
//! Test identities preserved: `TestRetryableErrorCodes`,
//! `TestErrorRecommendedDelays`.
//!
//! Exports: none - this module is test-only.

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

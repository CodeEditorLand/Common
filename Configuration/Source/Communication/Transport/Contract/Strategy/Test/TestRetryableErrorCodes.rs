//! # Transport::Strategy::Test::TestRetryableErrorCodes: the retryable and non-retryable classifications are pinned

/// The retryable and non-retryable classifications are pinned.
#[test]
fn Fn() {

	assert!(Code::Enum::ConnectionFailed.IsRetryable());

	assert!(Code::Enum::Timeout.IsRetryable());

	assert!(Code::Enum::RateLimited.IsRetryable());

	assert!(!Code::Enum::InvalidRequest.IsRetryable());

	assert!(!Code::Enum::NotFound.IsRetryable());
}

use super::super::Code;

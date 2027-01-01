//! # Transport::Strategy::Test::TestRetryableErrorCodes: the retryable and non-retryable classifications are pinned

/// The retryable and non-retryable classifications are pinned.
#[test]
fn Fn() {

	assert!(Code::StrategyCodeEnum::ConnectionFailed.IsRetryable());

	assert!(Code::StrategyCodeEnum::Timeout.IsRetryable());

	assert!(Code::StrategyCodeEnum::RateLimited.IsRetryable());

	assert!(!Code::StrategyCodeEnum::InvalidRequest.IsRetryable());

	assert!(!Code::StrategyCodeEnum::NotFound.IsRetryable());
}

use super::super::Code;

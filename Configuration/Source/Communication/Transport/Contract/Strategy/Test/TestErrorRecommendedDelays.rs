//! # Transport::Strategy::Test::TestErrorRecommendedDelays: the recommended delay for each retryable code and zero otherwise

/// The recommended delay for each retryable code and zero otherwise.
#[test]
fn Fn() {
	assert_eq!(
		Code::StrategyCodeEnum::ConnectionFailed
			.RecommendedRetryDelayMilliseconds(),
		1000
	);

	assert_eq!(
		Code::StrategyCodeEnum::Timeout.RecommendedRetryDelayMilliseconds(),
		500
	);

	assert_eq!(
		Code::StrategyCodeEnum::RateLimited.RecommendedRetryDelayMilliseconds(),
		2000
	);

	assert_eq!(
		Code::StrategyCodeEnum::InvalidRequest
			.RecommendedRetryDelayMilliseconds(),
		0
	);
}

use super::super::Code;

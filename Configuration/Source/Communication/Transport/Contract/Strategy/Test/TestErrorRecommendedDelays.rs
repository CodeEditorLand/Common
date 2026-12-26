//! # Transport::Strategy::Test::TestErrorRecommendedDelays: the recommended delay for each retryable code and zero otherwise

/// The recommended delay for each retryable code and zero otherwise.
#[test]
fn Fn() {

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

use super::super::Code;

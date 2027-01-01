//! # Transport::Error::Test::TestErrorContext: builder setters record method, correlation id and context

/// Builder setters record method, correlation id and context.
#[test]
fn Fn() {
	let Error = MessageErrorRow::New(
		Code::StrategyCodeEnum::Timeout,
		"Request timed out",
	)
	.WithMethod("ping")
	.WithCorrelationID("12345")
	.WithContext("endpoint", "localhost:50051");

	assert_eq!(Error.Method, Some("ping".to_string()));

	assert_eq!(Error.CorrelationID, Some("12345".to_string()));

	assert_eq!(
		Error.Context.get("endpoint"),
		Some(&"localhost:50051".to_string())
	);
}

use super::super::MessageErrorRow;
use crate::Transport::Strategy::Code;

//! # Transport::Response::Test::TestUnifiedResponseError: Failure sets the error and clears the success flag

/// `Failure` sets the error and clears the success flag.
#[test]
fn Fn() {

	let Response = MessageResponseRow::Failure(
		"req-456".to_string(),

		Error::ResponseErrorRow::New(ConnectionFailed, "Connection timeout"),

		None,
	);

	assert!(!Response.Success);

	assert_eq!(Response.CorrelationID, "req-456");

	assert!(Response.Error.is_some());

	assert_eq!(Response.Error.as_ref().unwrap().Code, ConnectionFailed);
}

use super::super::{Error, MessageResponseRow};

use crate::Transport::Strategy::Code::StrategyCodeEnum::ConnectionFailed;

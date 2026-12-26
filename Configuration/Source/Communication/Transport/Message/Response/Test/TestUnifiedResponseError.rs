//! # Transport::Response::Test::TestUnifiedResponseError: Failure sets the error and clears the success flag

/// `Failure` sets the error and clears the success flag.
#[test]
fn Fn() {

	let Response = Struct::Failure(
		"req-456".to_string(),

		Error::Struct::New(ConnectionFailed, "Connection timeout"),

		None,
	);

	assert!(!Response.Success);

	assert_eq!(Response.CorrelationIdentifier, "req-456");

	assert!(Response.Error.is_some());

	assert_eq!(Response.Error.as_ref().unwrap().Code, ConnectionFailed);
}

use super::super::{Error, Struct};

use crate::Transport::Strategy::Code::Enum::ConnectionFailed;

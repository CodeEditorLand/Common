//! # Transport::Error::Test::TestErrorContext: builder setters record method, correlation id and context

/// Builder setters record method, correlation id and context.
#[test]
fn Fn() {

	let Error = Struct::New(Code::Enum::Timeout, "Request timed out")
		.WithMethod("ping")
		.WithCorrelationIdentifier("12345")
		.WithContext("endpoint", "localhost:50051");

	assert_eq!(Error.Method, Some("ping".to_string()));

	assert_eq!(Error.CorrelationIdentifier, Some("12345".to_string()));

	assert_eq!(
		Error.Context.get("endpoint"),

		Some(&"localhost:50051".to_string())
	);
}

use super::super::Struct;

use crate::Transport::Strategy::Code;

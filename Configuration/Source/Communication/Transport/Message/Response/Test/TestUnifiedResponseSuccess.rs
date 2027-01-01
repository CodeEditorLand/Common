//! # Transport::Response::Test::TestUnifiedResponseSuccess: Success sets the success flag, correlation id and payload

/// `Success` sets the success flag, correlation id and payload.
#[test]
fn Fn() {
	let Response =
		MessageResponseRow::Success("req-123".to_string(), b"result".to_vec());

	assert!(Response.Success);

	assert_eq!(Response.CorrelationID, "req-123");

	assert_eq!(Response.Payload, b"result");

	assert!(Response.Error.is_none());
}

use super::super::MessageResponseRow;

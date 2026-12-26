//! # Transport::Response::Test::TestUnifiedResponseFromTransportError: FromTransportError copies the code and message

/// `FromTransportError` copies the code and message from a transport error.
#[test]
fn Fn() {

	let TransportErrorValue =
		TransportError::Struct::New(ConnectionFailed, "Conn failed")
			.WithMethod("test.method");

	let Response =
		Struct::FromTransportError("req-789".to_string(), &TransportErrorValue);

	assert!(!Response.Success);

	assert_eq!(Response.Error.as_ref().unwrap().Code, ConnectionFailed);

	assert!(Response.Error.as_ref().unwrap().Message.contains("Conn failed"));
}

use super::super::Struct;

use crate::Transport::{
	Error as TransportError,
	Strategy::Code::Enum::ConnectionFailed,
};

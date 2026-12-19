//! # Transport::Response::Test: construction and validation
//!
//! ## Contract
//!
//! - Proves `Success` and `Failure` set the success flag, correlation id and
//!   error as stated; `FromTransportError` copies the code and message;
//!   `Validate` accepts a valid reply and refuses an empty correlation id and
//!   a failure with no error.
//! - `MUST NOT` accept a failure without an error: the validation test pins
//!   `Err`.
//!
//! ## Limits
//!
//! - Test-only; it asserts no wire encoding or transport behaviour.
//! - Test identities: `TestUnifiedResponseSuccess`,
//!   `TestUnifiedResponseError`, `TestUnifiedResponseFromTransportError`,
//!   `TestResponseValidation`.

use super::{
	super::{Error as TransportError, Strategy::Code::Enum::ConnectionFailed},
	Error,
	Struct,
};

/// `Success` sets the success flag, correlation id and payload.
#[test]
fn TestUnifiedResponseSuccess() {
	let Response = Struct::Success("req-123".to_string(), b"result".to_vec());

	assert!(Response.Success);

	assert_eq!(Response.CorrelationIdentifier, "req-123");

	assert_eq!(Response.Payload, b"result");

	assert!(Response.Error.is_none());
}

/// `Failure` sets the error and clears the success flag.
#[test]
fn TestUnifiedResponseError() {
	let Failure = Error::Struct::New(ConnectionFailed, "Connection timeout");

	let Response = Struct::Failure("req-456".to_string(), Failure, None);

	assert!(!Response.Success);

	assert_eq!(Response.CorrelationIdentifier, "req-456");

	assert!(Response.Error.is_some());

	assert_eq!(Response.Error.as_ref().unwrap().Code, ConnectionFailed);
}

/// `FromTransportError` copies the code and message from a transport error.
#[test]
fn TestUnifiedResponseFromTransportError() {
	let TransportErrorValue =
		TransportError::Struct::New(ConnectionFailed, "Conn failed")
			.WithMethod("test.method");

	let Response =
		Struct::FromTransportError("req-789".to_string(), &TransportErrorValue);

	assert!(!Response.Success);

	assert_eq!(Response.Error.as_ref().unwrap().Code, ConnectionFailed);

	assert!(Response.Error.as_ref().unwrap().Message.contains("Conn failed"));
}

/// `Validate` refuses an empty correlation id and a failure with no error.
#[test]
fn TestResponseValidation() {
	let Response = Struct::Success("abc".to_string(), Vec::new());

	assert!(Response.Validate().is_ok());

	let mut Invalid = Response.clone();

	Invalid.CorrelationIdentifier = String::new();

	assert!(Invalid.Validate().is_err());

	let mut Invalid2 = Response.clone();

	Invalid2.Success = false;

	Invalid2.Error = None;

	assert!(Invalid2.Validate().is_err());
}

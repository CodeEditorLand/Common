//! # Transport::Response::Tests: construction and validation
//!
//! Test identities preserved: `TestUnifiedResponseSuccess`,
//! `TestUnifiedResponseError`, `TestUnifiedResponseFromTransportError`,
//! `TestResponseValidation`.
//!
//! Exports: none - this module is test-only.

use super::super::Error as TransportError;
use super::super::Strategy::Code::Enum::ConnectionFailed;
use super::{Error, Struct};

#[test]
fn TestUnifiedResponseSuccess() {
	let Response = Struct::Success("req-123".to_string(), b"result".to_vec());

	assert!(Response.Success);

	assert_eq!(Response.CorrelationIdentifier, "req-123");

	assert_eq!(Response.Payload, b"result");

	assert!(Response.Error.is_none());
}

#[test]
fn TestUnifiedResponseError() {
	let Failure = Error::Struct::New(ConnectionFailed, "Connection timeout");

	let Response = Struct::Failure("req-456".to_string(), Failure, None);

	assert!(!Response.Success);

	assert_eq!(Response.CorrelationIdentifier, "req-456");

	assert!(Response.Error.is_some());

	assert_eq!(Response.Error.as_ref().unwrap().Code, ConnectionFailed);
}

#[test]
fn TestUnifiedResponseFromTransportError() {
	let TransportErrorValue = TransportError::Struct::New(
		ConnectionFailed,
		"Conn failed",
	)
	.WithMethod("test.method");

	let Response =
		Struct::FromTransportError("req-789".to_string(), &TransportErrorValue);

	assert!(!Response.Success);

	assert_eq!(Response.Error.as_ref().unwrap().Code, ConnectionFailed);

	assert!(
		Response.Error.as_ref().unwrap().Message.contains("Conn failed")
	);
}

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

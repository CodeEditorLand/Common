//! # Transport::Request::Tests: construction, builder and validation
//!
//! Test identities preserved: `TestUnifiedRequestCreation`,
//! `TestUnifiedRequestBuilder`, `TestUnifiedRequestValidation`.
//!
//! Exports: none - this module is test-only.

use super::super::Type;
use super::Struct;

#[test]
fn TestUnifiedRequestCreation() {
	let Request = Struct::New("test.method");

	assert!(!Request.Method.is_empty());

	assert!(Request.CorrelationIdentifier.is_some());

	assert_eq!(Request.Payload, Vec::<u8>::new());

	assert!(Request.Metadata.is_empty());

	assert!(Request.TransportHint.is_none());
}

#[test]
fn TestUnifiedRequestBuilder() {
	let Request = Struct::New("fileSystem.readFile")
		.WithPayload(b"{\"path\": \"/tmp/test.txt\"}".to_vec())
		.WithTimeout(5000)
		.WithPriority(10)
		.WithMetadata(
			"traceparent",
			"00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01",
		)
		.WithTransportHint(Type::Enum::gRPC);

	assert_eq!(Request.Method, "fileSystem.readFile");

	assert_eq!(Request.Payload, b"{\"path\": \"/tmp/test.txt\"}");

	assert_eq!(Request.TimeoutMilliseconds(), Some(5000));

	assert_eq!(Request.Priority(), Some(10));

	assert_eq!(Request.TransportHint, Some(Type::Enum::gRPC));

	assert!(Request.Metadata.contains_key("traceparent"));
}

#[test]
fn TestUnifiedRequestValidation() {
	let mut Request = Struct::New("valid.method");

	assert!(Request.Validate().is_ok());

	Request.Method = String::new();

	assert!(Request.Validate().is_err());

	Request.Method = "valid.method".to_string();

	Request.CorrelationIdentifier = Some("".to_string());

	assert!(Request.Validate().is_err());
}

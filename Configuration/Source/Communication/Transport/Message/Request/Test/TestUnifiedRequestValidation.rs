//! # Transport::Request::Test::TestUnifiedRequestValidation: Validate accepts a valid request and refuses an empty method or correlation id

/// `Validate` accepts a valid request and refuses an empty method or
/// correlation id.
#[test]
fn Fn() {

	let mut Request = MessageRequestRow::New("valid.method");

	assert!(Request.Validate().is_ok());

	Request.Method = String::new();

	assert!(Request.Validate().is_err());

	Request.Method = "valid.method".to_string();

	Request.CorrelationID = Some("".to_string());

	assert!(Request.Validate().is_err());
}

use super::super::MessageRequestRow;

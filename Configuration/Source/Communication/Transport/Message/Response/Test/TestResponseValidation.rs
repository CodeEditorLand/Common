//! # Transport::Response::Test::TestResponseValidation: Validate refuses an empty correlation id and a failure with no error

/// `Validate` refuses an empty correlation id and a failure with no error.
#[test]
fn Fn() {

	let Response = MessageResponseRow::Success("abc".to_string(), Vec::new());

	assert!(Response.Validate().is_ok());

	let mut Invalid = Response.clone();

	Invalid.CorrelationID = String::new();

	assert!(Invalid.Validate().is_err());

	let mut Invalid2 = Response.clone();

	Invalid2.Success = false;

	Invalid2.Error = None;

	assert!(Invalid2.Validate().is_err());
}

use super::super::MessageResponseRow;

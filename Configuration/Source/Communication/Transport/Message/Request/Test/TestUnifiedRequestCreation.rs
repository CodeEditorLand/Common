//! # Transport::Request::Test::TestUnifiedRequestCreation: New sets a correlation id and leaves payload, metadata and hint empty

/// `New` sets a correlation id and leaves payload, metadata and hint
/// empty.
#[test]
fn Fn() {

	let Request = MessageRequestRow::New("test.method");

	assert!(!Request.Method.is_empty());

	assert!(Request.CorrelationID.is_some());

	assert_eq!(Request.Payload, Vec::<u8>::new());

	assert!(Request.Metadata.is_empty());

	assert!(Request.TransportHint.is_none());
}

use super::super::MessageRequestRow;

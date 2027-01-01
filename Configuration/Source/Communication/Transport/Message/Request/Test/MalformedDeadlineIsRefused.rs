//! # Transport::Request::Test::MalformedDeadlineIsRefused: a deadline that cannot be parsed must be refused

/// A deadline that cannot be parsed must be refused: dropping it silently
/// would run the request with no bound at all.
#[test]
fn Fn() {
	assert!(
		MessageRequestRow::New("valid.method")
			.WithMetadata("timeout_ms", "soon")
			.Validate()
			.is_err()
	);

	assert!(
		MessageRequestRow::New("valid.method")
			.WithMetadata("timeout_ms", "0")
			.Validate()
			.is_err()
	);

	assert!(
		MessageRequestRow::New("valid.method")
			.WithTimeout(5000)
			.Validate()
			.is_ok()
	);
}

use super::super::MessageRequestRow;

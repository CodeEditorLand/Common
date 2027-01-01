//! # Transport::Error::Test::TestErrorIsRetryable: retryability delegates to the error code

/// Retryability delegates to the error code.
#[test]
fn Fn() {

	assert!(MessageErrorRow::Connection("Connection failed").IsRetryable());

	assert!(!MessageErrorRow::InvalidRequest("Bad params").IsRetryable());
}

use super::super::MessageErrorRow;

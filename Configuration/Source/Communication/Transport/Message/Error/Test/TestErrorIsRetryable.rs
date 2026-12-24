//! # Transport::Error::Test::TestErrorIsRetryable: retryability delegates to the error code

use super::super::Struct;

/// Retryability delegates to the error code.
#[test]
fn Fn() {
	assert!(Struct::Connection("Connection failed").IsRetryable());

	assert!(!Struct::InvalidRequest("Bad params").IsRetryable());
}

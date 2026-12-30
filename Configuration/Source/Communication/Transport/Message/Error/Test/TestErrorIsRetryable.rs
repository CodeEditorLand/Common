//! # Transport::Error::Test::TestErrorIsRetryable: retryability delegates to the error code

/// Retryability delegates to the error code.
#[test]
fn Fn() {

	assert!(Struct::Connection("Connection failed").IsRetryable());

	assert!(!Struct::InvalidRequest("Bad params").IsRetryable());
}

use super::super::Struct;

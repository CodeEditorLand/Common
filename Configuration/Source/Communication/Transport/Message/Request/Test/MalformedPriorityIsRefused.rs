//! # Transport::Request::Test::MalformedPriorityIsRefused: a non-numeric priority is refused

/// A non-numeric priority is refused while a numeric one is accepted.
#[test]
fn Fn() {

	assert!(
		Struct::New("valid.method")
			.WithMetadata("priority", "high")
			.Validate()
			.is_err()
	);

	assert!(Struct::New("valid.method").WithPriority(5).Validate().is_ok());
}

use super::super::Struct;

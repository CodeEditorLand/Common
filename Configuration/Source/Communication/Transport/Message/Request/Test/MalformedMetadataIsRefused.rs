//! # Transport::Request::Test::MalformedMetadataIsRefused: empty keys, non-token keys and control characters are refused

/// Empty keys, non-token keys and values with control characters are
/// refused.
#[test]
fn Fn() {

	assert!(
		Struct::New("valid.method")
			.WithMetadata("", "value")
			.Validate()
			.is_err()
	);

	assert!(
		Struct::New("valid.method")
			.WithMetadata("bad key", "value")
			.Validate()
			.is_err()
	);

	assert!(
		Struct::New("valid.method")
			.WithMetadata("key", "line\nbreak")
			.Validate()
			.is_err()
	);

	assert!(
		Struct::New("valid.method")
			.WithMetadata(
				"traceparent",

				"00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01",
			)
			.Validate()
			.is_ok()
	);
}

use super::super::Struct;

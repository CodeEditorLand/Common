//! # Transport::Type::Test::TestDefaultDetector: the default detector reports gRPC as available

/// The default detector reports gRPC as available.
#[test]
fn Fn() {
	assert!(
		Default::TypeDefault::ListAvailable()
			.contains(&TransportMessageEnum::gRPC)
	);
}

use super::super::{Default, TransportMessageEnum};
